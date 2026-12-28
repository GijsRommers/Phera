//! Calls by name that the interpreter loop prepares without the VM.
//!
//! ```php
//! namespace App;
//! $name = trim($input);   // InitCall: App\trim if declared, else \trim
//! log_line($name);        // InitCall of a PHP function declared elsewhere
//! ```
//!
//! The first `InitCall` of a name goes through the VM, which finds the
//! function (with PHP's namespace fallback, at the instruction itself for an
//! unqualified name in a namespace) and remembers what it found for the
//! file, or for that instruction. A declared function cannot go away, so
//! from then on the loop prepares the call from that record: a window for a
//! PHP function, or a window and the callee's description for native code.
//! A name not linked yet, or a callee that is a method or closure, answers
//! [`Step::Slow`] without having changed anything.

use phera_bytecode::{Instruction, Reg, SymbolId};

use phera_extension_api::{NativeFn, NativeId, Registry};
use phera_value::Value;

use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::pending::{LinkedFunction, prepare_general};
use crate::calls::prepared_call::CallKind;
use crate::calls::prepared_call::{PreparedCall, PreparedCallee};
use crate::class_function::ClassFunction;
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast::{duplicate, store};
use crate::intrinsics::Intrinsic;
use crate::unit_caches::{CachedSite, NamedTarget};

/// What the loop does for an `InitCall`, decided while the file's record
/// is borrowed, so that nothing of it is cloned but a general callee.
enum NamedCall {
    Php(FunctionIndex),
    /// A synchronous native function: its number and how many registers
    /// its arguments take.
    Native(NativeId, usize),
    General(Callee),
    /// A class query whose arguments are all there, or a question about the
    /// arguments of the running function: the position of its `Call`, where
    /// its result goes, and that result.
    Answered(usize, Reg, Value),
}

/// [`Machine::named_target`] for the instruction before position `ip` of
/// `function`.
#[inline(always)]
pub(crate) fn named_target_at(
    code: &CodeTable,
    function: FunctionIndex,
    ip: usize,
    symbol: SymbolId,
) -> NamedTarget {
    let (_, cache, facts) = code.function_parts(function);
    let Some(calls) = cache.named_calls() else {
        return NamedTarget::Unknown;
    };
    let Some(link) = calls.links.get(symbol.index()).map(std::cell::Cell::get) else {
        return NamedTarget::Unknown;
    };
    if link.per_site
        && !cache
            .site_position(facts, ip)
            .is_some_and(|at| calls.is_bound(at))
    {
        return NamedTarget::Unknown;
    }
    link.target
}

impl Machine<'_> {
    /// `InitCall` of a function the file has linked already.
    #[inline(never)]
    pub(super) fn init_call<const GUARDED: bool>(
        &mut self,
        position: &Position,
        symbol: SymbolId,
    ) -> Step {
        let position = *position;
        let call = match self.named_target(position, symbol) {
            NamedTarget::Php(function) => NamedCall::Php(function),
            NamedTarget::Native(id, slots) => NamedCall::Native(id, slots as usize),
            NamedTarget::Class(ClassFunction::ClassMethods)
                if let Some(step) = self.consume_method_names(position) =>
            {
                return step;
            }
            NamedTarget::Class(query)
                if let Some((call, dst, answer)) =
                    self.borrowed_class_query::<GUARDED>(position, query) =>
            {
                return self.store_query_answer::<GUARDED>(position, call, dst, answer);
            }
            // The full record: a general callee, or what this site bound.
            NamedTarget::Class(_) | NamedTarget::Other | NamedTarget::Diverged => {
                let decide = |linked: &LinkedFunction| {
                    if let LinkedFunction::Other(Callee {
                        target: CallTarget::Intrinsic(intrinsic),
                        ..
                    }) = linked
                        && let Some(answered) = self.arguments_at_site(position, *intrinsic)
                    {
                        return Some(answered);
                    }
                    if let LinkedFunction::Other(Callee {
                        target: CallTarget::Intrinsic(Intrinsic::Class(function)),
                        ..
                    }) = linked
                        && let Some(answered) =
                            self.class_query_at_site::<GUARDED>(position, *function)
                    {
                        return Some(answered);
                    }
                    named_call(linked, self.registry)
                };
                match self.linked(position, symbol, decide).flatten() {
                    Some(call) => call,
                    None => return Step::Slow,
                }
            }
            NamedTarget::Unknown => return Step::Slow,
        };

        match call {
            NamedCall::Php(function) => {
                return self.enter_with_sends::<GUARDED>(
                    position,
                    function,
                    CallKind::Function,
                    None,
                    None,
                );
            }
            // A lean record (see `calls::native_calls`).
            NamedCall::Native(id, slots) => {
                let (stack, registers) = (&mut *self.stack, &mut *self.registers);
                let base = registers.len();
                registers.grow_to(base + slots);
                stack.push_call(PreparedCall::new(PreparedCallee::Native(id), base), None);
            }
            NamedCall::General(callee) => prepare_general(self.stack, self.registers, callee),
            NamedCall::Answered(call, destination, answer) => {
                return self.finish_class_query(position, (call, destination), answer);
            }
        }
        self.continue_call::<GUARDED>(position, self.runs_lean())
    }

    /// `func_get_args()` and `func_num_args()`: the frame that runs has the
    /// answer, and no call is prepared.
    #[inline]
    fn arguments_at_site(&self, position: Position, intrinsic: Intrinsic) -> Option<NamedCall> {
        if !matches!(intrinsic, Intrinsic::FuncGetArgs | Intrinsic::FuncNumArgs) {
            return None;
        }
        let code = self.code.instructions(position.frame.function);
        let Some(&Instruction::Call { dst, .. }) = code.get(position.ip) else {
            return None;
        };
        let frame = self.frame_view(position.frame);
        frame.function_id()?;
        let answer = match intrinsic {
            Intrinsic::FuncNumArgs => Value::Int(frame.argument_count() as i64),
            _ => frame.arguments_from(0),
        };
        Some(NamedCall::Answered(position.ip, dst, answer))
    }

    /// A direct consumer of get_class_methods() can read the names
    /// without constructing an array or interning its strings. Only skip
    /// the materialization for an empty temporary with a single consumer.
    #[inline(never)]
    fn consume_method_names(&mut self, position: Position) -> Option<Step> {
        use super::sync_native::PureNative;
        use Instruction as I;
        if !self.runs_lean() || self.count_instructions {
            return None;
        }
        let facts = self.code.facts(position.frame.function);
        let cache = self.code.unit_cache(facts);
        let base = position.frame.base();
        let [send, I::Call { dst: list, .. }, next, ..] = facts.instructions.get(position.ip..)?
        else {
            return None;
        };
        if self.registers.stored_at(base + list.index())?.is_some() {
            return None;
        }
        let target = match *send {
            I::SendLocal { local } => self.registers.stored_at(base + local.index())?.as_ref()?,
            I::SendConst { constant } => cache.constants.get(constant.index())?,
            _ => return None,
        };
        let class = self.classes.loaded_class(target)?;
        let names = self
            .classes
            .visible_method_names(class, self.caller_scope(position));
        let consumer = position.ip + 2;
        let (after, dst, value) = if let I::CallNativeDirect {
            function,
            args,
            count: 2,
            dst,
            ..
        } = *next
        {
            let link = cache.direct_native(function.index())?;
            if args.index() + 1 != list.index()
                || !link.runs_in_place(2)
                || !matches!(link.pure, Some(PureNative::Implode))
                || crate::fast::owns_heap_values(self.registers.stored_at(base + dst.index())?)
            {
                return None;
            }
            let separator = self
                .registers
                .stored_at(base + args.index())?
                .as_ref()?
                .as_str_bytes()?;
            let mut out = phera_value::StringBuilder::new();
            for (index, name) in names.enumerate() {
                if index != 0 {
                    out.push(separator);
                }
                out.push(name);
            }
            // The join consumes both argument slots. The list never
            // occupied its slot and the separator is a plain string.
            drop(self.registers.take_defined(base + args.index()));
            (consumer + 1, dst, Value::from(out))
        } else {
            let (dst, after) = super::window_natives::count_of_list(facts, consumer, *list)?;
            if crate::fast::owns_heap_values(self.registers.stored_at(base + dst.index())?) {
                return None;
            }
            (after, dst, Value::Int(names.count() as i64))
        };
        Some(self.store_query_answer::<true>(position, after - 1, dst, value))
    }

    /// Queries whose sends borrow all operands. There are no temporary
    /// registers to release and no argument window on either side.
    #[inline(never)]
    fn borrowed_class_query<const GUARDED: bool>(
        &self,
        position: Position,
        function: ClassFunction,
    ) -> Option<(usize, Reg, Value)> {
        let code = self.code.instructions(position.frame.function);
        let base = position.frame.base();
        match *code.get(position.ip..)? {
            [
                Instruction::SendConst { constant },
                Instruction::Call { dst, .. },
                ..,
            ] if function == ClassFunction::ClassUses => {
                let constants = &self.code.cache(position.frame.function).constants;
                let name = constants.get(constant.index())?;
                // A literal naming the declaring class already identifies
                // the linked class. Aliases and other spellings still resolve.
                let class = self
                    .code
                    .facts(position.frame.function)
                    .class()
                    .map(|index| self.classes.class(index).as_ref())
                    .filter(|class| name.as_str_bytes() == Some(class.name.as_bytes()))
                    .or_else(|| self.classes.loaded_class(name))?;
                // Count the linked traits directly when the array has
                // no other reader. An occupied scratch slot must still
                // release its old value at the original call.
                if !GUARDED
                    && !self.count_instructions
                    && self.registers.stored_at(base + dst.index())?.is_none()
                    && let Some((result, after)) = super::window_natives::count_of_list(
                        self.code.facts(position.frame.function),
                        position.ip + 2,
                        dst,
                    )
                {
                    return Some((
                        after - 1,
                        result,
                        Value::Int(class.trait_names.len() as i64),
                    ));
                }
                let answer = crate::class_listings::class_uses(class);
                Some((position.ip + 1, dst, answer))
            }
            [
                Instruction::SendPath { path },
                Instruction::SendLocal { local },
                Instruction::Call { dst, .. },
                ..,
            ] if function == ClassFunction::MethodExists => {
                let Some(Value::Object(object)) = self.this_argument(position, path)? else {
                    return None;
                };
                let name = self.registers.stored_at(base + local.index())?.as_ref()?;
                let name = super::registers::borrow_operand(name)?;
                let answer = self.classes.object_method_exists(object, &name)?;
                Some((position.ip + 2, dst, answer))
            }
            _ => None,
        }
    }

    /// `method_exists($object, 'name')` and the other class queries, read
    /// from the operands of the sends between the `InitCall` and its `Call`:
    /// the answer needs the class table alone, so no call is prepared.
    /// `None`, with nothing changed, when an argument needs code of its own
    /// or the class table cannot tell (`ClassTable::plain_class_answer`).
    #[inline(never)]
    fn class_query_at_site<const GUARDED: bool>(
        &self,
        position: Position,
        function: ClassFunction,
    ) -> Option<NamedCall> {
        let code = self.code.instructions(position.frame.function);
        let base = position.frame.base();
        let mut arguments = [const { None }; 3];
        for (sent, ip) in (position.ip..).enumerate() {
            let value = match *code.get(ip)? {
                Instruction::Call { dst, .. } => {
                    let answer = self
                        .classes
                        .plain_class_answer(function, &arguments[..sent])?;
                    return Some(NamedCall::Answered(ip, dst, answer));
                }
                Instruction::SendConst { constant } => {
                    let constants = &self.code.cache(position.frame.function).constants;
                    constants.get(constant.index())?.clone()
                }
                Instruction::SendPath { path } => {
                    self.this_argument(position, path)?.as_ref()?.clone()
                }
                // A temporary that may be the last handle on an object with
                // a destructor is released by the call itself.
                Instruction::SendTake { .. } if GUARDED => return None,
                Instruction::SendLocal { local: src }
                | Instruction::SendValue { src, .. }
                | Instruction::SendTake { src, .. } => {
                    let operand = self.registers.slot_at(base + src.index());
                    let value = operand.as_deref()?.as_ref()?.try_deref().ok()?;
                    duplicate(&value)
                }
                _ => return None,
            };
            *arguments.get_mut(sent)? = Some(value);
        }
        None
    }

    /// Stores what [`Self::class_query_at_site`] answered and goes on after
    /// the `Call`. The temporaries sent are used up, as by their sends.
    fn finish_class_query(
        &mut self,
        position: Position,
        (call, destination): (usize, Reg),
        answer: Value,
    ) -> Step {
        let base = position.frame.base();
        let code = self.code.instructions(position.frame.function);
        for instruction in &code[position.ip..call] {
            if let Instruction::SendTake { src, .. } = instruction {
                drop(self.registers.take_defined(base + src.index()));
            }
        }
        self.store_query_answer::<true>(position, call, destination, answer)
    }

    fn store_query_answer<const GUARDED: bool>(
        &mut self,
        position: Position,
        call: usize,
        destination: Reg,
        answer: Value,
    ) -> Step {
        let mut next = call + 1;
        let due = self.spend_work();
        let slots = &mut self.registers.tail_mut(position.frame.base());
        if !GUARDED && !due && !self.count_instructions {
            super::window_natives::store_result(
                self.code.facts(position.frame.function),
                &mut next,
                slots,
                destination,
                answer,
            );
        } else {
            let _ = store::<true, _>(slots, destination, answer);
        }
        if due {
            self.publish(next);
            return Step::Yield;
        }
        Step::Done(next)
    }

    /// What the file's cell for `symbol` says this site calls: no `RefCell`
    /// is borrowed and nothing is looked up (see `NamedCalls`). A cell of
    /// an unqualified name in a namespace holds only at a site that bound
    /// its callee; [`NamedTarget::Unknown`] anywhere else.
    #[inline(always)]
    fn named_target(&self, position: Position, symbol: SymbolId) -> NamedTarget {
        named_target_at(self.code, position.frame.function, position.ip, symbol)
    }

    /// `decide` applied to what the file, or for a namespace fallback this
    /// instruction, linked the name to.
    fn linked<R>(
        &self,
        position: Position,
        symbol: SymbolId,
        decide: impl FnOnce(&LinkedFunction) -> R,
    ) -> Option<R> {
        self.linked_at((position.frame.function, position.ip), symbol, decide)
    }

    /// [`Self::linked`] for the instruction before position `ip` of
    /// `function`.
    pub(crate) fn linked_at<R>(
        &self,
        (function, ip): (FunctionIndex, usize),
        symbol: SymbolId,
        decide: impl FnOnce(&LinkedFunction) -> R,
    ) -> Option<R> {
        let cache = self.code.cache(function);
        let symbols = cache.symbols.try_borrow().ok()?;
        let linked = symbols.get(symbol.index())?.as_ref()?;
        if !matches!(linked, LinkedFunction::NamespaceFallback) {
            return Some(decide(linked));
        }
        // The VM keys the site by the position after the instruction,
        // which is where the loop stands now.
        self.code
            .read_site(function, ip, |site| match site {
                CachedSite::Function(linked) => Some(decide(linked)),
                _ => None,
            })
            .flatten()
    }
}

/// How the loop prepares a call of `linked`, if it does: a PHP function, a
/// synchronous native function linked from a name, or other native code
/// (the callee's description). Methods and closures go to the VM.
fn named_call(linked: &LinkedFunction, registry: &Registry) -> Option<NamedCall> {
    match linked {
        LinkedFunction::Php(function) => Some(NamedCall::Php(*function)),
        LinkedFunction::Other(Callee {
            argument_binding: ArgumentBinding::Caller,
            target: CallTarget::Native(id),
            ..
        }) if let Some(entry) = registry.function_at(*id)
            && matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_)) =>
        {
            Some(NamedCall::Native(*id, entry.params.len().max(1)))
        }
        LinkedFunction::Other(callee)
            if matches!(
                callee.target,
                CallTarget::Native(_) | CallTarget::Intrinsic(_)
            ) =>
        {
            Some(NamedCall::General(callee.clone()))
        }
        _ => None,
    }
}
