//! Stack-local PHP activations. The ordinary 16-byte Frame is also the trace
//! record. Its base is virtual until the first operation needing the VM.
//! No handler that can call PHP, diagnose or unwind sees a virtual window.
//! On a miss the deepest activation grows the backing store once and each
//! caller fills its own disjoint range as Rust returns. The caller's IP is
//! already past the call, so no successful effect can be replayed.

use super::{
    CompiledExit, NativeAotCtx,
    direct::{self, DirectClass, DirectFn},
};
use crate::calls::{frame::Frame, prepared_call::CallKind};
use crate::code_table::FunctionShape;
use crate::unit_caches::{PropSite, StaticCallMode, StaticSite};
use phera_bytecode::{FunctionId, IterId, MethodSiteId, Reg};
use phera_bytecode::{Instruction as I, SymbolId};
use phera_value::Value;

/// Generated entry. Only the outer activation already owns a VM window.
pub type AotCommittedFn =
    fn(&mut NativeAotCtx<'_, '_, false>, &mut AotShadowFrame, &mut [Option<Value>]) -> Outcome;

/// Resolved PHP target with the context needed by its call window.
pub struct Target {
    function: DirectFn,
    this: Option<Value>,
    called: DirectClass,
    kind: CallKind,
}

impl Target {
    fn free(function: DirectFn) -> Self {
        Self {
            function,
            this: None,
            called: DirectClass::NONE,
            kind: CallKind::Function,
        }
    }
}

pub struct AotShadowFrame {
    pub function: DirectFn,
    pub this: Option<Value>,
    pub called: DirectClass,
    pub ip: u32,
    base: usize,
    end: usize,
    depth: usize,
}

/// A normal PHP return, a return to the outer VM frame, or a suspended
/// operation whose operands are now in their canonical registers.
pub enum Outcome {
    Value(Value),
    Exit(CompiledExit),
}

impl<const G: bool> NativeAotCtx<'_, '_, G> {
    /// Entry from the VM. Never move a reference cell into a value-only body.
    pub fn committed_entry(&mut self, resume: u32, body: AotCommittedFn) -> CompiledExit {
        if G || self.depth >= super::MAX_AOT_DEPTH {
            return CompiledExit::InterpretFrame { ip: resume };
        }
        // A call often feeds a return directly. Its source is already in
        // the canonical window, so there is nothing to move to Rust.
        if resume != 0 {
            match self
                .machine
                .code
                .instructions(self.frame.function)
                .get(resume as usize)
            {
                Some(I::Return { src }) => return self.return_at(resume, Some(*src)),
                Some(I::ReturnNull) => return self.return_at(resume, None),
                _ => {}
            }
        }
        let mut frame = AotShadowFrame {
            function: self.direct_here(),
            this: self.direct_this(),
            called: self.direct_called(),
            ip: resume,
            base: self.base,
            end: self.machine.registers.len(),
            depth: self.stack_depth,
        };
        let mut ctx = NativeAotCtx::<false>::new(self.machine, self.frame, self.depth);
        loop {
            let Outcome::Exit(exit) = body(&mut ctx, &mut frame, &mut []) else {
                unreachable!()
            };
            let CompiledExit::Interpret { ip } = exit else {
                return exit;
            };
            if ctx.machine.stack.depth() != frame.depth {
                return CompiledExit::InterpretFrame { ip };
            }
            // Resolve cold sites and run synchronous VM helpers here, including
            // lean natives. Async calls resume through the normal continuation.
            let Some(&op) = ctx
                .machine
                .code
                .instructions(ctx.frame.function)
                .get(ip as usize)
            else {
                return exit;
            };
            let step = match op {
                phera_bytecode::Instruction::Return { src } => return ctx.return_at(ip, Some(src)),
                phera_bytecode::Instruction::ReturnNull => return ctx.return_at(ip, None),
                phera_bytecode::Instruction::CallNativeDirect {
                    function,
                    args,
                    count,
                    dst,
                    result,
                } => ctx
                    .call_native_direct(ip, function, (args, count), dst, result)
                    .map(|()| ip + 1),
                I::CallMethod { site, dst, .. } => ctx.call_method_at(ip, site, dst),
                I::CallDirect { .. } | I::Call { .. } | I::New { .. } | I::Clone { .. } => {
                    ctx.vm_step(ip, op)
                }
                // A miss often starts a whole sequence of VM-only ops
                // (prepare, sends, binder). Keep the window in place until
                // the next call or return instead of swapping it per op.
                _ => return CompiledExit::InterpretFrame { ip },
            };
            match step {
                Ok(next) => {
                    frame.ip = next;
                    frame.end = ctx.machine.registers.len();
                }
                Err(CompiledExit::Interpret { ip }) => return CompiledExit::InterpretFrame { ip },
                Err(exit) => return exit,
            }
        }
    }
}

impl NativeAotCtx<'_, '_, false> {
    /// The caller clears the dedicated argument temporaries on success.
    /// On a diagnostic the handler has already run, so with_locals yields
    /// with the next IP after restoring every caller.
    pub fn committed_native(
        &mut self,
        symbol: SymbolId,
        args: &mut [Option<Value>],
        dst: Reg,
    ) -> Option<Value> {
        self.machine.native_from_locals(symbol, args, dst)
    }

    pub fn committed_backedge(&mut self) -> Option<()> {
        if self.machine.work + 1 >= super::YIELD_AFTER_STEPS {
            return None;
        }
        self.machine.work += 1;
        Some(())
    }
    /// The closure's None means only the instruction at shadow.ip declined.
    /// A descendant may already have published a more deeply nested miss.
    #[inline(always)]
    pub fn with_locals<const N: usize>(
        &mut self,
        shadow: &mut AotShadowFrame,
        args: &mut [Option<Value>],
        run: impl FnOnce(&mut Self, &mut AotShadowFrame, &mut [Option<Value>; N]) -> Option<Option<Reg>>,
    ) -> Outcome {
        let outer = shadow.depth == self.stack_depth;
        let mut locals = [const { None }; N];
        if outer {
            let window = self.machine.registers.window_mut(shadow.base, N);
            if window.len() != N || window.iter().flatten().any(Value::is_reference) {
                return Outcome::Exit(CompiledExit::InterpretFrame { ip: shadow.ip });
            }
            locals.swap_with_slice(window);
        } else {
            locals[..args.len()].swap_with_slice(args);
        }
        let returned = run(self, shadow, &mut locals);
        if outer {
            self.machine
                .registers
                .window_mut(shadow.base, N)
                .swap_with_slice(&mut locals);
            if let Some(src) = returned {
                return Outcome::Exit(self.return_at(shadow.ip, src));
            }
        } else {
            if let Some(src) = returned {
                let value = match src {
                    Some(reg) => locals[reg.index()].as_ref().map(direct::copy),
                    None => Some(Value::Null),
                };
                if let Some(mut value) = value
                    && self.direct_return(shadow.function, &mut value)
                {
                    self.machine.stack.pop_for_return();
                    return Outcome::Value(value);
                }
            }
            self.materialize(shadow, &mut locals);
        }
        let replay = self.machine.stack.handed_back.is_some();
        if self.machine.stack.depth() == shadow.depth {
            self.machine
                .publish(shadow.ip as usize + usize::from(replay));
        }
        let ip = self.top_ip();
        Outcome::Exit(if replay {
            CompiledExit::Yield { ip }
        } else {
            CompiledExit::Interpret { ip }
        })
    }

    #[cold]
    fn materialize(&mut self, frame: &mut AotShadowFrame, locals: &mut [Option<Value>]) {
        self.machine.registers.grow_to(frame.end);
        if frame.called != DirectClass::NONE {
            self.machine.stack.extras_mut(frame.depth - 1).called = Some(frame.called.0);
        }
        if let Some(this) = frame.this.take() {
            self.machine.registers.put_empty(frame.base - 1, this);
        }
        self.machine
            .registers
            .window_mut(frame.base, locals.len())
            .swap_with_slice(locals);
    }

    /// Store the snapshot in the ordinary per-depth iterator slot. The
    /// cursor then survives a call, yield, catch or VM handoff unchanged.
    pub fn committed_iter_start(
        &mut self,
        s: &AotShadowFrame,
        iter: IterId,
        src: &Value,
    ) -> Option<()> {
        use crate::calls::frame::{IteratorState, TraversalMode};
        let Value::Array(array) = src else {
            return None;
        };
        let extras = self.machine.stack.current_extras_mut();
        if !extras.iterators.is_free(iter.0) {
            return None;
        }
        extras.iterators.insert(
            iter.0,
            IteratorState {
                snapshot: Some(array.clone()),
                traversal: None,
                traversal_mode: TraversalMode::Value,
                property_hooks: None,
                source: None,
                position: None,
                started: false,
                bulk_resume: false,
            },
        );
        if s.depth == self.stack_depth {
            self.frame = *self.machine.stack.current().expect("active foreach frame");
        }
        Some(())
    }

    pub fn committed_iter_next(
        &mut self,
        iter: IterId,
        key: Option<Reg>,
        value: Reg,
        locals: &mut [Option<Value>],
    ) -> Option<bool> {
        let iters = &mut self.machine.stack.current_extras_present()?.iterators;
        // Object traversal may invoke PHP and needs a materialized stack.
        iters.get_mut(iter.0)?.snapshot.as_ref()?;
        let mut next = 0;
        let end = phera_bytecode::Target(1);
        let done = match key {
            Some(key) => {
                crate::iteration::keyed_step(iter, (key, value), end, iters, locals, &mut next)
            }
            None => crate::iteration::snapshot_step(iter, value, end, iters, locals, &mut next),
        };
        done.then_some(next == 0)
    }

    pub fn committed_iter_end(&mut self, iter: IterId) -> Option<()> {
        self.machine
            .stack
            .current_extras_present()?
            .iterators
            .take_by_value(iter.0)?;
        Some(())
    }

    /// Same-unit function calls use the unit's live declaration table.
    pub fn committed_function(&self, caller: DirectFn, id: FunctionId) -> Option<Target> {
        let first = self.machine.code.facts(caller.0).unit_first;
        self.machine
            .code
            .declared_facts(first, id.index())
            .map(|(f, _)| Target::free(DirectFn(f)))
    }

    pub fn committed_method(
        &mut self,
        parent: &AotShadowFrame,
        site: MethodSiteId,
        this: Value,
        result: (u32, Reg),
        args: &mut [Option<Value>],
        consume: &mut [Option<Value>],
    ) -> Option<Value> {
        if let Some(function) = self.cached_method(parent.function, site, &this, args.len() as u32)
        {
            let target = Target {
                function,
                this: Some(this),
                called: DirectClass::NONE,
                kind: CallKind::Method,
            };
            return self.committed_call(parent, target, result, args, consume, None);
        }
        let value = self.direct_native_method(parent.function, site, &this, args)?;
        for slot in consume {
            direct::clear(slot);
        }
        Some(value)
    }

    pub fn committed_named(
        &mut self,
        parent: &AotShadowFrame,
        symbol: SymbolId,
        result: (u32, Reg),
        args: &mut [Option<Value>],
    ) -> Option<Value> {
        if let Some(function) = self.cached_named(parent.function, symbol, parent.ip) {
            return self.committed_call(
                parent,
                Target::free(function),
                result,
                args,
                &mut [],
                None,
            );
        }
        self.direct_named_native(parent.function, (symbol, parent.ip), args)
    }

    /// The static site is keyed by scope and, for static::, called class.
    /// A forwarding self:: or parent:: preserves the caller's called class.
    pub fn committed_static(
        &mut self,
        parent: &AotShadowFrame,
        symbols: (SymbolId, SymbolId),
        result: (u32, Reg),
        args: &mut [Option<Value>],
    ) -> Option<Value> {
        let f = parent.function;
        let (_, cache, facts) = self.machine.code.function_parts(f.0);
        let at = cache.site_position(facts, parent.ip as usize + 1)?;
        let Some(site) = cache.static_site(at) else {
            return self.direct_parent_native(f, symbols, parent.this.as_ref(), args);
        };
        let scope = PropSite::scope_bits(facts.class());
        let late = || self.called_class(f, parent.this.as_ref(), parent.called);
        if site.scope & !StaticSite::LATE != scope
            || (site.scope & StaticSite::LATE != 0 && late()? != site.call.called)
        {
            return None;
        }
        let (this, called) = match site.call.mode {
            StaticCallMode::Instance => (Some(parent.this.clone()?), DirectClass::NONE),
            StaticCallMode::Static => (None, DirectClass(site.call.called)),
            StaticCallMode::Forward => (None, DirectClass(late().unwrap_or(site.call.called))),
        };
        let target = Target {
            function: DirectFn(site.call.function),
            this,
            called,
            kind: CallKind::Method,
        };
        self.committed_call(parent, target, result, args, &mut [], None)
    }

    /// Statically named edges can inline through the registry identity
    /// check. Overrides always run the actual loaded entry.
    #[inline(always)]
    pub fn committed_call(
        &mut self,
        parent: &AotShadowFrame,
        target: Target,
        result: (u32, Reg),
        args: &mut [Option<Value>],
        consume: &mut [Option<Value>],
        expected: Option<AotCommittedFn>,
    ) -> Option<Value> {
        let (entry, mut child) = self.prepare_committed(parent, target, result, args, consume)?;
        let outcome = match expected {
            Some(known) if std::ptr::fn_addr_eq(known, entry) => known(self, &mut child, args),
            _ => entry(self, &mut child, args),
        };
        match outcome {
            Outcome::Value(value) => Some(value),
            Outcome::Exit(_) => None,
        }
    }

    /// All guards run before consuming caller temporaries. After push the
    /// only outcomes are a value or a fully materialized continuation.
    #[inline(never)]
    fn prepare_committed(
        &mut self,
        parent: &AotShadowFrame,
        Target {
            function,
            this,
            called,
            kind,
        }: Target,
        (after, dst): (u32, Reg),
        args: &mut [Option<Value>],
        consume: &mut [Option<Value>],
    ) -> Option<(AotCommittedFn, AotShadowFrame)> {
        let body = self.machine.code.compiled_body(function.0)?;
        let entry = body.committed?;
        let facts = self.machine.code.facts(function.0);
        if facts.shape != FunctionShape::Plain
            || args.len() < facts.required as usize
            || args.len() > facts.parameters as usize
            || args.len() > facts.registers as usize
            || body.yields_to_fast_tier(facts)
            || parent.depth >= self.machine.frame_limit
            || parent.depth - self.stack_depth + self.depth as usize
                >= super::MAX_AOT_DEPTH as usize
            || self.machine.work + 1 >= super::YIELD_AFTER_STEPS
        {
            return None;
        }
        for (index, arg) in args.iter_mut().enumerate() {
            let value = arg.as_mut()?;
            if value.is_reference() || !self.direct_param(function, index, value) {
                return None;
            }
        }
        let base = parent.end + kind.prefix();
        let mut frame = Frame::of_kind(function.0, kind, base, Some(dst))
            .with_fast_return(facts.is_fast_return());
        if args.len() < facts.parameters as usize {
            frame = frame.with_passed(args.len());
        }
        let child = AotShadowFrame {
            function,
            this,
            called,
            ip: 0,
            base,
            end: base + facts.registers as usize,
            depth: parent.depth + 1,
        };
        for slot in consume {
            direct::clear(slot);
        }
        self.machine.work += 1;
        self.machine.publish(after as usize);
        self.machine.stack.push(frame);
        Some((entry, child))
    }
}
