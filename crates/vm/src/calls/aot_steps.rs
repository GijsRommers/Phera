//! One entry point per instruction for native AOT code.
//!
//! ```php
//! $user = new User($name);      // New, SendLocal, Call
//! return $this->items[$key];    // Fetch of a property element path
//! ```
//!
//! [`Machine::step`] finds an instruction's handler with one `match` over
//! every instruction. Generated native code already knows which
//! instruction it runs, so `crate::native_aot::NativeAotCtx` calls the
//! handler below directly: no `Instruction` is built and no `match` runs.
//! Each function does exactly what the arm of `step` (or `further_step`,
//! `cold_step`) for that instruction does, and answers the same [`Step`].

use phera_bytecode::{
    BinaryOp, CallResult, ClassBinding, ConstId, FetchMode, FinallyEntry, IncDec, Instruction,
    IterId, NameId, NativeSiteId, PathId, Reg, StaticId, SymbolId, Target, TypeId,
};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};

impl Machine<'_> {
    /// `Fetch` of a path: a declared property's elements first, then the
    /// cases `further_step` takes.
    #[inline(always)]
    pub(crate) fn aot_fetch_path<const G: bool>(
        &mut self,
        position: Position,
        (dst, path, mode): (Reg, PathId, FetchMode),
    ) -> Step {
        self.fetch_path::<G>(
            &Instruction::Fetch { dst, path, mode },
            position,
            (dst, path, mode),
        )
    }

    /// `FetchIndex` once the inner loop's integer-key step has declined.
    #[inline(always)]
    pub(crate) fn aot_fetch_index<const G: bool>(
        &mut self,
        position: Position,
        (dst, base, index, mode): (Reg, Reg, Reg, FetchMode),
    ) -> Step {
        self.fetch_index::<G>(position, (dst, base, index, mode))
    }

    #[inline(always)]
    pub(crate) fn aot_assign_path<const G: bool>(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
    ) -> Step {
        self.assign_path_step::<G>(position, path, src)
    }

    #[inline(always)]
    pub(crate) fn aot_assign_path_from_local<const G: bool>(
        &mut self,
        position: Position,
        (path, src, dst): (PathId, Reg, Reg),
    ) -> Step {
        self.assign_path_from_local_step::<G>(position, (path, src, dst))
    }

    #[inline(always)]
    pub(crate) fn aot_assign_op_path<const G: bool>(
        &mut self,
        position: Position,
        (op, dst, path, src): (BinaryOp, Reg, PathId, Reg),
    ) -> Step {
        self.assign_operation::<G>(position, (op, dst), path, src)
    }

    #[inline(always)]
    pub(crate) fn aot_inc_dec_path<const G: bool>(
        &mut self,
        position: Position,
        (mode, dst, path): (IncDec, Reg, PathId),
    ) -> Step {
        self.inc_dec_path_step::<G>(position, (mode, dst), path)
    }

    #[inline(always)]
    pub(crate) fn aot_unset_path<const G: bool>(
        &mut self,
        position: Position,
        path: PathId,
    ) -> Step {
        self.unset_path_step::<G>(position, path)
    }

    #[inline(always)]
    pub(crate) fn aot_new_object<const G: bool>(
        &mut self,
        position: Position,
        class: SymbolId,
    ) -> Step {
        self.new_object::<G>(position, class)
    }

    #[inline(always)]
    pub(crate) fn aot_init_method_call<const G: bool>(
        &mut self,
        position: Position,
        receiver: Reg,
        method: NameId,
    ) -> Step {
        self.prepare_method::<G>(position, receiver, method)
    }

    #[inline(always)]
    pub(crate) fn aot_init_call<const G: bool>(
        &mut self,
        position: Position,
        function: SymbolId,
    ) -> Step {
        self.init_call::<G>(position, function)
    }

    #[inline(always)]
    pub(crate) fn aot_init_static_call<const G: bool>(
        &mut self,
        position: Position,
        (class, method): (SymbolId, SymbolId),
        binding: ClassBinding,
    ) -> Step {
        self.prepare_static::<G>(position, (class, method), binding)
    }

    #[inline(always)]
    pub(crate) fn aot_init_dynamic_call<const G: bool>(
        &mut self,
        position: Position,
        callee: Reg,
    ) -> Step {
        self.prepare_closure::<G>(position, callee)
    }

    #[inline(always)]
    pub(crate) fn aot_static_call<const G: bool>(
        &mut self,
        position: Position,
        (class, method): (Reg, Reg),
        binding: ClassBinding,
    ) -> Step {
        self.prepare_dynamic_static::<G>(position, class, method, binding)
    }

    /// `DynamicMethodCall` (`$object->$name(...)`): a computed name
    /// resolved on a PHP class, its window reserved as `InitMethodCall`
    /// reserves one.
    #[inline(always)]
    pub(crate) fn aot_dynamic_method_call<const G: bool>(
        &mut self,
        position: Position,
        receiver: Reg,
        method: Reg,
    ) -> Step {
        self.prepare_dynamic_method::<G>(position, receiver, method)
    }

    /// `BindStatic` of a static variable that already has a value: the
    /// local is bound and code continues at `initialized`. The first run
    /// (the initializer) is the general path's.
    #[inline(always)]
    pub(crate) fn aot_bind_static<const G: bool>(
        &mut self,
        position: Position,
        local: Reg,
        variable: StaticId,
        initialized: Target,
    ) -> Step {
        self.bind_initialized_static::<G>(position, local, variable, initialized)
    }

    /// `SendSpread` of a list array into a positional call.
    #[inline(always)]
    pub(crate) fn aot_send_spread(&mut self, position: Position, src: Reg) -> Step {
        self.send_array_spread(position, src)
    }

    #[inline(always)]
    pub(crate) fn aot_send_value(&mut self, position: Position, src: Reg) -> Step {
        self.send(position, src)
    }

    /// `SendTake`: a temporary read once, moved into the callee's window. A
    /// reference, or a call on the general path, gets it back.
    #[inline(always)]
    pub(crate) fn aot_send_take(&mut self, position: Position, src: Reg) -> Step {
        let slot = position.frame.base() + src.index();
        match self.registers.take_defined(slot) {
            Some(value) if !matches!(value, Value::Reference(_)) => {
                match self.send_owned(position, value) {
                    Ok(step) => step,
                    Err(value) => {
                        self.registers.put(slot, value);
                        Step::Slow
                    }
                }
            }
            other => {
                if let Some(value) = other {
                    self.registers.put(slot, value);
                }
                Step::Slow
            }
        }
    }

    #[inline(always)]
    pub(crate) fn aot_send_local(&mut self, position: Position, local: Reg) -> Step {
        match self.send(position, local) {
            Step::Slow => self.send_reference(position, local),
            done => done,
        }
    }

    #[inline(always)]
    pub(crate) fn aot_send_const(&mut self, position: Position, constant: ConstId) -> Step {
        match self
            .code
            .cache(position.frame.function)
            .constants
            .get(constant.index())
        {
            Some(literal) => match self.send_owned(position, literal.clone()) {
                Ok(step) => step,
                Err(_) => Step::Slow,
            },
            None => Step::Slow,
        }
    }

    #[inline(always)]
    pub(crate) fn aot_send_path(&mut self, position: Position, path: PathId) -> Step {
        self.send_path_value(position, path)
    }

    /// `Call` of the prepared call on top of the call stack.
    #[inline(always)]
    pub(crate) fn aot_call_prepared<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
    ) -> Step {
        self.enter_prepared::<G>(position, dst)
    }

    #[inline(always)]
    pub(crate) fn aot_call_native_direct<const G: bool>(
        &mut self,
        position: Position,
        (function, args, count, dst, _result): (SymbolId, Reg, u16, Reg, CallResult),
    ) -> Step {
        self.call_native_direct::<G>(position, function, (args, count), dst)
    }

    #[inline(always)]
    pub(crate) fn aot_call_native_site<const G: bool>(
        &mut self,
        position: Position,
        site: NativeSiteId,
        dst: Reg,
    ) -> Step {
        self.call_native_site::<G>(position, site, dst)
    }

    #[inline(always)]
    pub(crate) fn aot_guarded_native_site<const G: bool>(
        &mut self,
        position: Position,
        site: NativeSiteId,
        dst: Reg,
    ) -> Step {
        self.guarded_native_site::<G>(position, site, dst)
    }

    #[inline(always)]
    pub(crate) fn aot_check_type(&self, position: Position, local: Reg, ty: TypeId) -> Step {
        self.check_type(position, local, ty)
    }

    #[inline(always)]
    pub(crate) fn aot_fetch_class_name<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        class: SymbolId,
    ) -> Step {
        self.fetch_class_name::<G>(position, dst, class)
    }

    #[inline(always)]
    pub(crate) fn aot_fetch_class_constant<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        (class, name): (Reg, NameId),
    ) -> Step {
        self.fetch_class_constant::<G>(position, dst, (class, name))
    }

    #[inline(always)]
    pub(crate) fn aot_fetch_named_class_constant<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        (class, name): (SymbolId, NameId),
    ) -> Step {
        self.fetch_named_class_constant::<G>(position, dst, (class, name))
    }

    #[inline(always)]
    pub(crate) fn aot_fetch_constant<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        constant: SymbolId,
    ) -> Step {
        self.fetch_known_constant::<G>(position, dst, constant)
    }

    #[inline(always)]
    pub(crate) fn aot_instance_of<const G: bool>(
        &mut self,
        position: Position,
        (dst, src, class): (Reg, Reg, SymbolId),
    ) -> Step {
        self.instance_of::<G>(position, dst, src, class)
    }

    #[inline(always)]
    pub(crate) fn aot_instance_of_branch<const G: bool>(
        &mut self,
        position: Position,
        (src, class, target): (Reg, SymbolId, Target),
        jump_if: bool,
    ) -> Step {
        self.instance_of_branch::<G>(position, src, class, target, jump_if)
    }

    #[inline(always)]
    pub(crate) fn aot_in_literal_array<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        (needle, haystack, strict): (Reg, ConstId, bool),
    ) -> Step {
        self.in_literal_array::<G>(position, dst, (needle, haystack, strict))
    }

    /// `Clone` without `with`: the guarded loop leaves it to the VM, which
    /// orders the releases a `__clone` can see.
    #[inline(always)]
    pub(crate) fn aot_clone_object<const G: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        src: Reg,
    ) -> Step {
        if G {
            return Step::Slow;
        }
        self.clone_object(position, dst, src)
    }

    #[inline(always)]
    pub(crate) fn aot_iter_start<const G: bool>(
        &mut self,
        position: Position,
        iter: IterId,
        src: Reg,
    ) -> Step {
        self.start_array_iteration::<G>(position, iter, src)
    }

    #[inline(always)]
    pub(crate) fn aot_iter_end<const G: bool>(&mut self, position: Position, iter: IterId) -> Step {
        self.end_array_iteration::<G>(position, iter)
    }

    /// `IterNext` over an array snapshot in a frame with a side table.
    #[inline(always)]
    pub(crate) fn aot_iter_next(
        &mut self,
        position: Position,
        (iter, value, end): (IterId, Reg, Target),
    ) -> Step {
        if !position.frame.has_extras() {
            return Step::Slow;
        }
        let Some(extras) = self.stack.current_extras_present() else {
            return Step::Slow;
        };
        let mut ip = position.ip;
        let slots = self.registers.tail_mut(position.frame.base());
        match crate::iteration::snapshot_step(
            iter,
            value,
            end,
            &mut extras.iterators,
            slots,
            &mut ip,
        ) {
            true => Step::Done(ip),
            false => Step::Slow,
        }
    }

    /// `IterNextKeyed` over an array snapshot in a frame with a side table,
    /// with the keyed-sum loop the interpreter recognises.
    #[inline(always)]
    pub(crate) fn aot_iter_next_keyed<const G: bool>(
        &mut self,
        position: Position,
        (iter, key, value, end): (IterId, Reg, Reg, Target),
    ) -> Step {
        if !position.frame.has_extras() {
            return Step::Slow;
        }
        let mut ip = position.ip;
        if !G
            && let Some(step) = self.try_keyed_add_loop(iter, (key, value), end, position, &mut ip)
        {
            return step;
        }
        let Some(extras) = self.stack.current_extras_present() else {
            return Step::Slow;
        };
        let slots = self.registers.tail_mut(position.frame.base());
        match crate::iteration::keyed_step(
            iter,
            (key, value),
            end,
            &mut extras.iterators,
            slots,
            &mut ip,
        ) {
            true => Step::Done(ip),
            false => Step::Slow,
        }
    }

    #[inline(always)]
    pub(crate) fn aot_receive_default(
        &self,
        position: Position,
        param: Reg,
        passed: Target,
    ) -> Step {
        self.receive_default(position, param, passed)
    }

    #[inline(always)]
    pub(crate) fn aot_guard_builtin(&self, position: Position) -> Step {
        if self
            .code
            .facts(position.frame.function)
            .builtin_bound(position.ip)
        {
            Step::Done(position.ip)
        } else {
            self.builtin_guard(position)
        }
    }

    #[inline(always)]
    pub(crate) fn aot_finally_call(
        &mut self,
        position: Position,
        (state, target, reason): (Reg, Target, FinallyEntry),
    ) -> Step {
        self.finally_call(position, state, target, reason)
    }

    #[inline(always)]
    pub(crate) fn aot_finally_return(&mut self, position: Position, state: Reg) -> Step {
        self.finally_return(position, state)
    }

    #[inline(always)]
    pub(crate) fn aot_finally_discard(&mut self, position: Position, state: Reg) -> Step {
        self.finally_discard(position, state)
    }

    /// `MakeReference` of a plain local (a by-reference argument of a
    /// direct native call, `preg_match($pattern, $subject, $matches)`).
    #[inline(always)]
    pub(crate) fn aot_make_reference(
        &mut self,
        position: Position,
        dst: Reg,
        path: PathId,
    ) -> Step {
        self.make_local_reference(position, dst, path)
    }

    /// `Echo` of a string or an integer while the output allows collecting
    /// it (see [`crate::output::EchoGate::allows`]): the bytes join what
    /// Tier 2 collects, which the VM writes as soon as the loop hands back,
    /// before anything else is written. Anything else, or output that must
    /// be written at once, takes the VM's path.
    #[inline(always)]
    pub(crate) fn aot_echo(&mut self, position: Position, src: Reg) -> Step {
        if !self.echo.is_some_and(crate::output::EchoGate::allows) {
            return Step::Slow;
        }
        let collected = &mut self
            .fast_stack
            .get_or_insert_with(|| Box::new(crate::fast_tier::FastStack::new()))
            .scratch
            .echo;
        match self.registers.slot_at(position.frame.base() + src.index()) {
            Some(Some(Value::InternedStr(text))) => collected.extend_from_slice(text.as_bytes()),
            Some(Some(Value::String(text))) => collected.extend_from_slice(text.as_bytes()),
            Some(Some(Value::Int(integer))) => {
                use std::io::Write as _;
                let _ = write!(collected, "{integer}");
            }
            _ => return Step::Slow,
        }
        Step::Done(position.ip)
    }

    /// `BindGlobal` of a global this request bound before.
    #[inline(always)]
    pub(crate) fn aot_bind_global<const G: bool>(
        &mut self,
        position: Position,
        local: Reg,
        name: NameId,
    ) -> Step {
        self.bind_known_global::<G>(position, local, name)
    }
}
