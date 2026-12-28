//! How a built-in that calls back becomes a native loop, and how the
//! interpreter loop starts and ends one itself.
//!
//! ```php
//! $active = array_filter($users, fn ($user) => $user->active);
//! usort($rows, function ($a, $b) { return $a['at'] <=> $b['at']; });
//! ```
//!
//! Most of these calls walk a few elements, so the call around the callbacks
//! costs more than they do. With a closure written in PHP, which is what
//! nearly all of them pass, the interpreter loop makes the state and enters
//! the first callback without leaving for the VM, and writes the result where
//! the call's goes after the last one. Any other callable (a name, `[$object,
//! 'method']`), and a call whose arguments the built-in converts or refuses,
//! goes to [`Vm::start_native_loop`], with nothing changed yet.
//!
//! Two kinds of call need no callback at all: one over an empty array, and
//! one whose callback is a single scalar expression over its parameters
//! ([`leaf_result`]).

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{Instruction, Reg};
use phera_extension_api::{NativeError, NativeFn, NativeId, Registry};
use phera_value::{ArrayKey, Object, PhpArray, Value};

use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::{
    BatchExit, HandedBack, Machine, Position, Step, YIELD_AFTER_STEPS,
};
use crate::calls::native_loop_callbacks::{by_value_code, walks_by_reference};
use crate::calls::native_loop_steps::{LoopTurn, Walk};
use crate::calls::native_loops::{FilterArguments, Kind, NativeLoop, Search};
use crate::calls::native_sorts::{NativeSort, UserSort};
use crate::calls::prepared_call::PreparedCall;
use crate::closures::{ClosureOrigin, ClosureState};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::error_traces::{NativeCallbackSite, NativeCaller};

/// A built-in over arrays that runs as a native loop.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopBuiltin {
    Map,
    Filter,
    Reduce,
    Walk,
    Search(Search),
    Sort(UserSort),
}

/// [`crate::loop_takes_direct_calls`].
pub(crate) fn takes_direct_calls(name: &str) -> bool {
    use crate::intrinsics::Intrinsic;
    matches!(Intrinsic::resolve_folded(name), Some(Intrinsic::ArrayMap))
        || LoopBuiltin::takes_direct_calls(name)
}

impl LoopBuiltin {
    /// `array_map` is an intrinsic, and has no entry to look up.
    pub(super) fn of(name: &str) -> Option<Self> {
        match name {
            "array_filter" => Some(Self::Filter),
            "array_reduce" => Some(Self::Reduce),
            "array_walk" => Some(Self::Walk),
            _ => UserSort::of(name)
                .map(Self::Sort)
                .or_else(|| Search::of(name).map(Self::Search)),
        }
    }

    /// Whether a direct call may pass the arguments of `name`, a built-in
    /// without a synchronous body, in the caller's registers. Those that
    /// change a variable (`usort`) keep the prepared call: `phera build` lends
    /// a variable to a direct call only when nothing, such as the closure that
    /// is passed, is made between the reference and the call.
    pub(super) fn takes_direct_calls(name: &str) -> bool {
        matches!(Self::of(name), Some(Self::Reduce | Self::Search(_)))
    }

    /// The one with number `id`, if that is one. They are all asynchronous.
    pub(crate) fn at(registry: &Registry, id: NativeId) -> Option<Self> {
        let entry = registry.function_at(id)?;
        matches!(entry.handler, NativeFn::Async(_))
            .then(|| Self::of(entry.name))
            .flatten()
    }

    /// The built-in's frame in traces, with the arguments it was given.
    fn site(self, arguments: Vec<Value>) -> NativeCaller {
        let name = match self {
            Self::Map => return NativeCaller::ArrayMap(arguments),
            Self::Filter => "array_filter",
            Self::Reduce => "array_reduce",
            Self::Walk => "array_walk",
            Self::Search(search) => search.name(),
            Self::Sort(sort) => sort.name(),
        };
        NativeCaller::Function { name, arguments }
    }
}

/// What a call of a [`LoopBuiltin`] asks for, read from its arguments.
struct LoopCall {
    kind: Kind,
    callback: Value,
    input: Shared<PhpArray>,
    /// The second array of `array_map($callback, $first, $second)`.
    second: Option<Shared<PhpArray>>,
    /// The result so far: `array_reduce`'s initial value, or what
    /// `array_find` and its like answer about an empty array.
    carry: Value,
    /// The variable a user sort sorts.
    sort: Option<(UserSort, Shared<RefCell<Value>>)>,
    /// The variable `array_walk` walks, and its third argument.
    walk: Option<(Shared<RefCell<Value>>, Option<Value>)>,
}

impl LoopCall {
    /// `None` for arguments the built-in converts, refuses or takes in a way
    /// a native loop does not know.
    fn of(builtin: LoopBuiltin, window: &[Option<Value>]) -> Option<Self> {
        let plain = |kind, callback: &Value, input: &Shared<PhpArray>, carry| Self {
            kind,
            callback: callback.clone(),
            input: input.clone(),
            second: None,
            carry,
            sort: None,
            walk: None,
        };
        Some(match (builtin, window) {
            (LoopBuiltin::Map, [Some(callback), Some(Value::Array(input))]) => {
                plain(Kind::Map, callback, input, Value::Null)
            }
            (
                LoopBuiltin::Map,
                [
                    Some(callback),
                    Some(Value::Array(first)),
                    Some(Value::Array(second)),
                ],
            ) => Self {
                second: Some(second.clone()),
                ..plain(Kind::Map2, callback, first, Value::Null)
            },
            (LoopBuiltin::Filter, [Some(Value::Array(input)), Some(callback), mode @ ..]) => {
                let arguments = match mode {
                    [] | [Some(Value::Int(0))] => FilterArguments::Value,
                    [Some(Value::Int(1))] => FilterArguments::Both,
                    [Some(Value::Int(2))] => FilterArguments::Key,
                    _ => return None,
                };
                plain(Kind::Filter(arguments), callback, input, Value::Null)
            }
            (LoopBuiltin::Reduce, [Some(Value::Array(input)), Some(callback), initial @ ..]) => {
                let carry = match initial {
                    [] => Value::Null,
                    [Some(initial)] if !initial.is_reference() => initial.clone(),
                    _ => return None,
                };
                plain(Kind::Reduce, callback, input, carry)
            }
            (LoopBuiltin::Search(search), [Some(Value::Array(input)), Some(callback)]) => {
                plain(Kind::Search(search), callback, input, search.undecided())
            }
            (LoopBuiltin::Walk, [Some(Value::Reference(variable)), Some(callback), extra @ ..]) => {
                let extra = match extra {
                    [] => None,
                    [Some(extra)] => Some(extra.deref().clone()),
                    _ => return None,
                };
                if !matches!(variable.try_borrow().as_deref(), Ok(Value::Array(_))) {
                    return None;
                }
                Self {
                    walk: Some((variable.clone(), extra)),
                    ..plain(Kind::Walk, callback, &PhpArray::empty_rc(), Value::Null)
                }
            }
            (LoopBuiltin::Sort(sort), [Some(Value::Reference(variable)), Some(callback)]) => {
                let held = variable.try_borrow().ok()?;
                let Value::Array(input) = &*held else {
                    return None;
                };
                Self {
                    sort: Some((sort, variable.clone())),
                    ..plain(Kind::Stepped, callback, input, Value::Null)
                }
            }
            _ => return None,
        })
    }

    /// The result of a call that has nothing to call back for.
    fn empty_result(&self) -> Option<Value> {
        if !self.input.is_empty()
            || self
                .second
                .as_ref()
                .is_some_and(|second| !second.is_empty())
            || self.walk.is_some()
        {
            return None;
        }
        Some(match self.kind {
            Kind::Map | Kind::Map2 | Kind::Filter(_) => Value::empty_array(),
            Kind::Stepped => Value::Bool(true),
            _ => self.carry.clone(),
        })
    }

    /// Takes the result of a call that ran no callback: a sorted array goes
    /// to the variable.
    fn settle(&self, result: Value) -> Option<Value> {
        match &self.sort {
            Some((_, variable)) if !self.input.is_empty() => {
                *variable.try_borrow_mut().ok()? = result;
                Some(Value::Bool(true))
            }
            _ => Some(result),
        }
    }

    /// The state whose first callback runs at `depth`.
    fn into_loop(
        self,
        depth: usize,
        destination: Reg,
        callee: Callee,
        by_reference: bool,
    ) -> NativeLoop {
        let first = self.input.first_position();
        let result = match self.kind {
            Kind::Map => PhpArray::with_capacity(self.input.len()),
            Kind::Map2 => PhpArray::with_capacity(
                self.input
                    .len()
                    .max(self.second.as_ref().map_or(0, |array| array.len())),
            ),
            _ => PhpArray::new(),
        };
        let sort = self
            .sort
            .map(|(which, variable)| Box::new(NativeSort::new(which, &self.input, variable)));
        let walk = self
            .walk
            .map(|(variable, extra)| Box::new(Walk::new(variable, extra, by_reference)));
        NativeLoop {
            input: self.input,
            position: first,
            second: self.second.map(|array| {
                let first = array.first_position();
                (array, first)
            }),
            result,
            carry: self.carry,
            sort,
            walk,
            ..NativeLoop::new(depth, destination, self.kind, callee)
        }
    }
}

impl Vm {
    /// `Call` of `builtin` as a native loop, when the call is one it takes
    /// (see the module); `None` with nothing changed otherwise.
    #[inline(never)]
    pub(super) fn start_native_loop(
        &mut self,
        destination: Reg,
        builtin: LoopBuiltin,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let call = *self.call_stack.top_call()?;
        let plain = call.is_plain()
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty)
            && self.error_handlers.pending.is_empty();
        if !plain || self.call_stack.nests_too_deep(&self.code) {
            return Ok(None);
        }
        let sent = call.sent as usize;
        let window = &self.registers.values(call.base(), sent)[..];
        let ends_in_php = self.object_ids.has_due() && arguments_run_code(window);
        let Some(wanted) = LoopCall::of(builtin, window) else {
            return Ok(None);
        };
        if !self.callable_ready_for_loop(&wanted.callback) {
            return Ok(None);
        }
        let Ok(callee) = self.resolve_callable(&wanted.callback) else {
            return Ok(None);
        };
        if !ends_in_php
            && let Some(result) = wanted
                .empty_result()
                .or_else(|| self.leaf_result_of(&callee, &wanted))
                .and_then(|result| wanted.settle(result))
        {
            self.call_stack.pop_call()?;
            self.registers.truncate(call.start());
            self.set(destination, result);
            return Ok(Some(None));
        }
        if matches!(wanted.kind, Kind::Map | Kind::Map2)
            && let Some(exit) = self.try_sync_native_array_map(
                &callee,
                &wanted.input,
                wanted.second.as_ref(),
                destination,
                call,
            )?
        {
            return Ok(Some(exit));
        }
        // Only `array_walk` passes a reference, its first argument.
        let by_reference = wanted.walk.is_some() && self.callback_takes_a_reference(&callee);
        if !by_reference && !self.callback_runs_on_the_frame_stack(&callee) {
            return Ok(None);
        }
        // The call is taken over: its arguments move to the callback site
        // that puts the built-in in traces while its callbacks run.
        let mut arguments = self.call_stack.native_arguments();
        for index in 0..sent {
            arguments.push(self.registers.take(call.base() + index));
        }
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        self.push_native_callback(builtin.site(arguments));
        let depth = self.call_stack.depth() + 1;
        let mut state = wanted.into_loop(depth, destination, callee, by_reference);
        let first = state.arguments();
        self.call_stack.native_loops.push(state);
        self.take_loop_turn(first.into())?;
        Ok(Some(None))
    }

    /// The result of a call that compiled code makes, `builtin` with the
    /// arguments in `window`, when its callback is a closure of one scalar
    /// expression: as [`Machine::start_loop`] answers it, before a call is
    /// prepared. `None` with nothing changed otherwise.
    #[inline(never)]
    pub(crate) fn answer_leaf_loop(
        &self,
        builtin: LoopBuiltin,
        window: &[Option<Value>],
    ) -> Option<Value> {
        if self.debugger.is_some()
            || self.count_instructions
            || self.object_ids.has_due()
            || !self.error_handlers.pending.is_empty()
            || self.call_stack.depth() >= self.frame_limit
        {
            return None;
        }
        if let Some(result) = leaf_answer(&self.code, builtin, window) {
            return Some(result);
        }
        // `leaf_answer` has tried the others.
        if builtin != LoopBuiltin::Reduce {
            return None;
        }
        let wanted = LoopCall::of(builtin, window)?;
        let Value::Object(closure) = &wanted.callback else {
            return None;
        };
        let native = closure.native.try_borrow().ok()?;
        let closure = native.as_ref()?.downcast_ref::<ClosureState>()?;
        if closure.origin != ClosureOrigin::Lexical {
            return None;
        }
        let function = closure.user_function()?;
        leaf_result(&self.code, function, &closure.captures, &wanted)
    }

    /// The call of `builtin` with the arguments in `window`, if
    /// [`Self::start_compiled_loop`] can start it: what
    /// [`Machine::enter_loop`] takes, but for built-ins that write to their
    /// argument. Changes nothing.
    pub(crate) fn compiled_loop(
        &self,
        builtin: LoopBuiltin,
        window: &[Option<Value>],
    ) -> Option<CompiledLoop> {
        if self.debugger.is_some()
            || self.count_instructions
            || self.object_ids.has_due()
            || self.pending_callbacks
            || !self.error_handlers.pending.is_empty()
        {
            return None;
        }
        let wanted = LoopCall::of(builtin, window)?;
        if wanted.walk.is_some() || wanted.sort.is_some() || wanted.empty_result().is_some() {
            return None;
        }
        let Value::Object(closure) = &wanted.callback else {
            return None;
        };
        let native = closure.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        if state.origin != ClosureOrigin::Lexical
            || !by_value_code(&self.code, state.user_function()?)
        {
            return None;
        }
        let callee = loop_callee(&self.code, closure, state)?;
        drop(native);
        Some(CompiledLoop {
            builtin,
            wanted,
            callee,
        })
    }

    /// Starts `call`, made from the frame on top with the arguments in
    /// `window`, up to its first callback.
    pub(crate) fn start_compiled_loop(
        &mut self,
        call: CompiledLoop,
        window: &mut [Option<Value>],
        destination: Reg,
    ) -> Result<(), NativeError> {
        let mut arguments = self.call_stack.native_arguments();
        arguments.extend(window.iter_mut().filter_map(Option::take));
        self.push_native_callback(call.builtin.site(arguments));
        let depth = self.call_stack.depth() + 1;
        let mut state = call
            .wanted
            .into_loop(depth, destination, call.callee, false);
        let first = state.arguments();
        self.call_stack.native_loops.push(state);
        self.take_loop_turn(first.into())
    }

    /// [`leaf_result`] for a resolved callable.
    #[inline(never)]
    fn leaf_result_of(&self, callee: &Callee, call: &LoopCall) -> Option<Value> {
        use crate::classes::{Invocation, MethodBody};
        if self.debugger.is_some()
            || self.count_instructions
            || self.call_stack.depth() >= self.frame_limit
        {
            return None;
        }
        match &callee.target {
            CallTarget::User(function) => leaf_result(&self.code, *function, &[], call),
            CallTarget::Method { method, context } if context.invocation == Invocation::Method => {
                let MethodBody::User(function) = method.body else {
                    return None;
                };
                leaf_result(&self.code, function, &[], call)
            }
            CallTarget::Closure(closure) => {
                let native = closure.native.try_borrow().ok()?;
                let closure = native.as_ref()?.downcast_ref::<ClosureState>()?;
                if closure.origin != ClosureOrigin::Lexical {
                    return None;
                }
                let function = closure.user_function()?;
                leaf_result(&self.code, function, &closure.captures, call)
            }
            CallTarget::Native(id) => {
                let (sort, _) = call.sort.as_ref()?;
                let entry = self.registry.function_at(*id)?;
                text_comparison_sort(entry.name, *sort, &call.input).map(Value::from)
            }
            _ => None,
        }
    }
}

impl Machine<'_> {
    /// `Call` of a prepared call that may be of a [`LoopBuiltin`].
    #[inline(never)]
    pub(super) fn start_prepared_loop(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
    ) -> Option<Step> {
        if !self.passes_an_object(call.base(), call.sent as usize) {
            return None;
        }
        let builtin = match self.stack.top_callee()?.target {
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::ArrayMap) => LoopBuiltin::Map,
            CallTarget::Native(id) => LoopBuiltin::at(self.registry, id)?,
            _ => return None,
        };
        if !call.is_plain()
            || self
                .stack
                .top_named()
                .is_some_and(|named| !named.is_empty())
        {
            return None;
        }
        let window = (call.base(), call.sent as usize);
        self.start_loop(position, builtin, window, Some(call.start()), destination)
    }

    /// Whether an argument that can be the callback is an object, as a
    /// closure is. Most built-ins get none, and are not looked up then.
    #[inline(always)]
    fn passes_an_object(&self, first: usize, count: usize) -> bool {
        (first..first + count.min(2)).any(|index| {
            matches!(
                self.registers.stored_at(index),
                Some(Some(Value::Object(_)))
            )
        })
    }

    /// `CallNativeDirect` that no body in place answered
    /// (`calls::window_natives`). Either one ran and raised something, which
    /// the VM publishes, or it may name a [`LoopBuiltin`], which finds its
    /// arguments in the caller's registers.
    #[inline(never)]
    pub(super) fn start_direct_loop(
        &mut self,
        position: &Position,
        facts: &crate::function_facts::FunctionFacts,
        instruction: &Instruction,
    ) -> Step {
        let position = *position;
        if let Some(raised) = self.natives.raised.take() {
            self.publish(position.ip);
            self.stack.handed_back = Some(HandedBack::Lean(raised));
            return Step::Yield;
        }
        let Instruction::CallNativeDirect {
            function,
            args,
            count,
            dst: destination,
            ..
        } = *instruction
        else {
            return Step::Slow;
        };
        let count = usize::from(count);
        let Some(link) = self
            .code
            .unit_cache(facts)
            .direct_native(function.index())
            .filter(|link| link.takes(count))
        else {
            return Step::Slow;
        };
        let first = position.frame.base() + args.index();
        let builtin = if link.is_array_map() {
            Some(LoopBuiltin::Map)
        } else if self.passes_an_object(first, count) {
            LoopBuiltin::at(self.registry, link.id)
        } else {
            None
        };
        builtin
            .and_then(|builtin| {
                self.start_loop(position, builtin, (first, count), None, destination)
            })
            .unwrap_or(Step::Slow)
    }

    /// Starts `builtin` on the `count` arguments from register `first`, when
    /// its callback is a closure the loop can enter. `prepared` is where the
    /// window of its prepared call starts, if it has one. `None`, with
    /// nothing changed, for what the VM does.
    fn start_loop(
        &mut self,
        position: Position,
        builtin: LoopBuiltin,
        (first, count): (usize, usize),
        prepared: Option<usize>,
        destination: Reg,
    ) -> Option<Step> {
        if !self.runs_lean() || self.stack.depth() >= self.frame_limit {
            return None;
        }
        // Read where the arguments are: nothing is copied for these.
        let answer = if self.count_instructions {
            None
        } else {
            self.registers.with_arguments(first, count, |window| {
                leaf_answer(self.code, builtin, window).or_else(|| match builtin {
                    LoopBuiltin::Map => self.map_by_native(window),
                    _ => None,
                })
            })
        };
        if let Some(result) = answer {
            return self.end_without_calls(position, (first, count), prepared, destination, result);
        }
        self.enter_loop(position, builtin, (first, count), prepared, destination)
    }

    /// The rest of [`Self::start_loop`], for a call that may have callbacks
    /// to run.
    #[inline(never)]
    fn enter_loop(
        &mut self,
        position: Position,
        builtin: LoopBuiltin,
        (first, count): (usize, usize),
        prepared: Option<usize>,
        destination: Reg,
    ) -> Option<Step> {
        let wanted = self
            .registers
            .with_arguments(first, count, |window| LoopCall::of(builtin, window))?;
        let Value::Object(closure) = &wanted.callback else {
            return None;
        };
        let native = closure.native.try_borrow().ok()?;
        let closure_state = native.as_ref()?.downcast_ref::<ClosureState>()?;
        if closure_state.origin != ClosureOrigin::Lexical {
            return None;
        }
        let function = closure_state.user_function()?;
        let by_reference = wanted.walk.is_some() && walks_by_reference(self.code, function);
        if !by_reference && !by_value_code(self.code, function) {
            return None;
        }
        let without_calls = wanted.empty_result().or_else(|| {
            // `leaf_answer` has tried the others.
            (!self.count_instructions
                && !matches!(
                    wanted.kind,
                    Kind::Map | Kind::Filter(FilterArguments::Value)
                ))
            .then(|| leaf_result(self.code, function, &closure_state.captures, &wanted))
            .flatten()
        });
        if let Some(result) = without_calls {
            if self.ends_in_php(first, count) {
                return None;
            }
            let result = wanted.settle(result)?;
            drop(native);
            return self.end_without_calls(position, (first, count), prepared, destination, result);
        }
        if self.stack.nests_too_deep(self.code) {
            return None;
        }
        let callee = loop_callee(self.code, closure, closure_state)?;
        drop(native);
        let mut arguments = self.stack.native_arguments();
        for index in first..first + count {
            arguments.push(self.registers.take(index));
        }
        if let Some(start) = prepared {
            self.stack.pop_plain();
            self.registers.truncate(start);
        }
        // The caller goes on here after the last callback, and is a frame of
        // its traces until then.
        self.publish(position.ip);
        let depth = self.stack.depth() + 1;
        self.callback_sites.push(NativeCallbackSite {
            boundary: depth - 1,
            native: builtin.site(arguments),
        });
        let mut state = wanted.into_loop(depth, destination, callee, by_reference);
        let turn = state.arguments();
        self.stack.native_loops.push(state);
        Some(match turn {
            Ok(Some(mut arguments)) => match self.enter_next_callback(&mut arguments) {
                Some(_) if self.spend_work() => {
                    self.publish(0);
                    Step::Yield
                }
                Some(_) => Step::Switched(0),
                None => self.hand_to_native_loop(LoopTurn::Call(arguments)),
            },
            Ok(None) => self.finish_loop(),
            Err(error) => self.hand_to_native_loop(LoopTurn::Failed(error)),
        })
    }

    /// Whether the release of a call's arguments runs a destructor, which
    /// the VM does with the built-in in its trace.
    fn ends_in_php(&self, first: usize, count: usize) -> bool {
        self.ids.has_due()
            && self
                .registers
                .with_arguments(first, count, arguments_run_code)
    }

    /// The end of a call that needed no callback. `None`, with nothing
    /// changed, when the release of its arguments runs PHP code.
    fn end_without_calls(
        &mut self,
        position: Position,
        (first, count): (usize, usize),
        prepared: Option<usize>,
        destination: Reg,
        result: Value,
    ) -> Option<Step> {
        if self.ends_in_php(first, count) {
            return None;
        }
        match prepared {
            Some(start) => {
                self.stack.pop_plain();
                self.registers.truncate(start);
            }
            None => self.registers.clear_arguments(first, count),
        }
        self.registers
            .put(position.frame.base() + destination.index(), result);
        if self.spend_work() {
            self.publish(position.ip);
            return Some(Step::Yield);
        }
        Some(Step::Done(position.ip))
    }

    /// The innermost native loop is done, and the frame on top is its
    /// caller's: the result goes to the caller's register, and the caller
    /// goes on. The VM does it when compiled code made the call, or when a
    /// destructor has to run first.
    pub(super) fn finish_loop(&mut self) -> Step {
        let caller = match self.stack.current() {
            Some(caller) if self.stack.depth() > self.stop && !self.ids.has_doomed() => *caller,
            _ => return self.hand_to_native_loop(LoopTurn::Finished),
        };
        let Some(state) = self.stack.native_loops.pop() else {
            return Step::Slow;
        };
        let destination = state.destination;
        // As `Vm::finish_native_loop` lets go of them.
        let result = state.into_result();
        if let Some(arguments) = self.callback_sites.pop().and_then(loop_arguments) {
            self.stack.recycle_native_arguments(arguments);
        }
        self.registers
            .put_fast(caller.base() + destination.index(), result);
        Step::Switched(caller.ip())
    }
}

/// What a loop calls for a closure.
fn loop_callee(code: &CodeTable, closure: &Shared<Object>, state: &ClosureState) -> Option<Callee> {
    let described = state.describe(code).ok()?;
    Some(Callee {
        argument_binding: ArgumentBinding::Dynamic,
        target: CallTarget::Closure(closure.clone()),
        ..described
    })
}

/// A call of a built-in that compiled code makes and whose callback is a
/// closure, before anything of it is on the stack.
pub(crate) struct CompiledLoop {
    builtin: LoopBuiltin,
    wanted: LoopCall,
    callee: Callee,
}

/// The arguments the site of a native loop holds.
pub(super) fn loop_arguments(site: NativeCallbackSite) -> Option<Vec<Value>> {
    match site.native {
        NativeCaller::ArrayMap(arguments)
        | NativeCaller::Function { arguments, .. }
        | NativeCaller::Method { arguments, .. } => Some(arguments),
        _ => None,
    }
}

/// [`leaf_result`] of an `array_map` or `array_filter` with a closure, from
/// the arguments where they are.
fn leaf_answer(code: &CodeTable, builtin: LoopBuiltin, window: &[Option<Value>]) -> Option<Value> {
    let (callback, input) = match (builtin, window) {
        (LoopBuiltin::Map, [Some(Value::Object(callback)), Some(Value::Array(input))])
        | (LoopBuiltin::Filter, [Some(Value::Array(input)), Some(Value::Object(callback))]) => {
            (callback, input)
        }
        _ => return None,
    };
    if input.is_empty() || input.len() > YIELD_AFTER_STEPS || code.records_hot() {
        return None;
    }
    let native = callback.native.try_borrow().ok()?;
    let closure = native.as_ref()?.downcast_ref::<ClosureState>()?;
    if closure.origin != ClosureOrigin::Lexical {
        return None;
    }
    let function = closure.user_function()?;
    match builtin {
        LoopBuiltin::Map => map_binary_values(code, function, &closure.captures, input),
        _ => literal_values(code, function, input, false),
    }
    .map(Value::from)
}

/// The result of a call whose callback is one scalar expression, which needs
/// no frames. Until every result fits, the prepared call stays as it is, so
/// that the ordinary loop can report the first warning or error with its
/// trace: no callback has run yet.
fn leaf_result(
    code: &CodeTable,
    function: FunctionIndex,
    captures: &[Option<Value>],
    call: &LoopCall,
) -> Option<Value> {
    let input = &*call.input;
    // A profile has to count every call of the callback.
    if input.len() > YIELD_AFTER_STEPS || code.records_hot() {
        return None;
    }
    match call.kind {
        Kind::Map => map_binary_values(code, function, captures, input).map(Value::from),
        Kind::Filter(FilterArguments::Value) => {
            literal_values(code, function, input, false).map(Value::from)
        }
        Kind::Reduce | Kind::Stepped => {
            let facts = code.facts(function);
            if facts.parameters != 2
                || !facts.takes_values_only()
                || !plain_expression(code, function)
            {
                return None;
            }
            if let Some((sort, _)) = &call.sort {
                return integer_comparison_sort(facts, *sort, input).map(Value::from);
            }
            let leaf = super::fast_leaf::BinaryLeaf::of(facts)?;
            let mut sum = call.carry.clone();
            for element in input.values() {
                let args = [&sum, element];
                for (i, arg) in args.iter().enumerate() {
                    if facts.is_typed(i)
                        && !code.parameter_masks(function)[i]
                            .intersects(crate::types::own_type(arg))
                    {
                        return None;
                    }
                }
                sum = leaf.evaluate(|i| args.get(i).copied(), captures)?;
            }
            Some(sum)
        }
        _ => None,
    }
}

/// `array_map` with a callback of one binary expression: all of it, or nothing.
fn map_binary_values(
    code: &CodeTable,
    function: FunctionIndex,
    captures: &[Option<Value>],
    input: &PhpArray,
) -> Option<PhpArray> {
    use super::fast_leaf::BinaryLeaf;
    let facts = code.facts(function);
    if facts.parameters != 1 || !facts.takes_value(0) {
        return None;
    }
    let Some(leaf) = BinaryLeaf::of(facts) else {
        return literal_values(code, function, input, true);
    };
    let mut result = PhpArray::with_capacity(input.len());
    for (key, argument) in input.iter() {
        if facts.is_typed(0)
            && !code.parameter_masks(function)[0].intersects(crate::types::own_type(argument))
        {
            return None;
        }
        let value = leaf.evaluate(|index| (index == 0).then_some(argument), captures)?;
        result.insert(key, value);
    }
    Some(result)
}

fn plain_expression(code: &CodeTable, function: FunctionIndex) -> bool {
    let body = code.function(function);
    !body.returns_reference
        && !body.is_generator
        && code
            .local(function)
            .and_then(|index| code.unit(function).function_metadata.get(index))
            .is_none_or(|metadata| metadata.declaration.attributes.is_empty())
}

/// Keep the parameter/literal case out of the captured-expression map loop.
/// A filter preserves the original keys and values of retained entries.
#[inline(never)]
fn literal_values(
    code: &CodeTable,
    function: FunctionIndex,
    input: &PhpArray,
    map: bool,
) -> Option<PhpArray> {
    let facts = code.facts(function);
    let crate::function_facts::FunctionLeaf::ReturnBinaryInt(op, literal) = facts.leaf else {
        return None;
    };
    if facts.parameters != 1 || !facts.takes_value(0) || !plain_expression(code, function) {
        return None;
    }
    let literal = Value::Int(i64::from(literal));
    let mask = facts.is_typed(0).then(|| code.parameter_masks(function)[0]);
    // Made once the first element has a result: many a callback has none.
    let mut result = None;
    for (key, argument) in input.iter() {
        if mask.is_some_and(|mask| !mask.intersects(crate::types::own_type(argument))) {
            return None;
        }
        let value = super::fast_leaf::evaluate_binary(op, facts.return_mask, argument, &literal)?;
        let result = result.get_or_insert_with(|| PhpArray::with_capacity(input.len()));
        if map {
            result.insert(key, value);
        } else if matches!(value, Value::Double(f) if f.get().is_nan()) {
            return None;
        } else if phera_value::to_bool(&value) {
            result.insert(key, input.copy_element(argument));
        }
    }
    Some(result.unwrap_or_default())
}

/// A spaceship comparison of two untyped integer arguments defines a total
/// order. Preserve ties and the original keys where requested. References,
/// mixed inputs and every other comparator need the regular PHP sort.
fn integer_comparison_sort(
    facts: &crate::function_facts::FunctionFacts,
    sort: UserSort,
    input: &PhpArray,
) -> Option<PhpArray> {
    use crate::function_facts::FunctionLeaf;
    let FunctionLeaf::ReturnBinary(phera_bytecode::BinaryOp::Spaceship, left, right) = facts.leaf
    else {
        return None;
    };
    if facts.typed_parameters() != 0 || facts.return_mask.is_some() {
        return None;
    }
    let reverse = match (left.index(), right.index()) {
        (0, 1) => false,
        (1, 0) => true,
        _ => return None,
    };
    let mut entries = Vec::with_capacity(input.len());
    for (key, value) in input.iter() {
        let number = match (&key, value, sort) {
            (ArrayKey::Int(n), _, UserSort::Keys) => *n,
            (_, Value::Int(n), UserSort::Values | UserSort::ValuesWithKeys) => *n,
            _ => return None,
        };
        entries.push((number, key, value));
    }
    entries.sort_by_key(|(n, _, _)| if reverse { !*n } else { *n });
    let entries = entries.into_iter().map(|(_, key, value)| (key, value));
    sorted_copy(sort, input, entries)
}

/// `usort($names, 'strcmp')`: the order of strings by their bytes, which is
/// total and calls nothing, so that no comparison can be observed.
fn text_comparison_sort(name: &str, sort: UserSort, input: &PhpArray) -> Option<PhpArray> {
    let ignores_case = match name {
        "strcmp" => false,
        "strcasecmp" => true,
        _ => return None,
    };
    if input.len() > YIELD_AFTER_STEPS {
        return None;
    }
    fn text<'a>(sort: UserSort, (key, value): &'a (ArrayKey, &'a Value)) -> Option<&'a [u8]> {
        match (sort, key) {
            (UserSort::Keys, ArrayKey::Int(_)) => None,
            (UserSort::Keys, ArrayKey::String(key)) => Some(key.as_bytes()),
            (UserSort::Keys, ArrayKey::Interned(key)) => Some(key.as_bytes()),
            _ => value.as_str_bytes(),
        }
    }
    let mut entries: Vec<_> = input.iter().collect();
    if !entries.iter().all(|entry| text(sort, entry).is_some()) {
        return None;
    }
    entries.sort_by(|left, right| {
        let (left, right) = (
            text(sort, left).unwrap_or_default(),
            text(sort, right).unwrap_or_default(),
        );
        match ignores_case {
            true => {
                let left = left.iter().map(u8::to_ascii_lowercase);
                left.cmp(right.iter().map(u8::to_ascii_lowercase))
            }
            false => left.cmp(right),
        }
    });
    sorted_copy(sort, input, entries.into_iter())
}

/// The array that `sort` puts in the variable, of the entries of `input` in
/// their order.
fn sorted_copy<'a>(
    sort: UserSort,
    input: &PhpArray,
    entries: impl Iterator<Item = (ArrayKey, &'a Value)>,
) -> Option<PhpArray> {
    let mut sorted = PhpArray::with_capacity(input.len());
    for (key, value) in entries {
        let value = input.copy_element(value);
        if sort == UserSort::Values {
            sorted.push(value).ok()?;
        } else {
            sorted.insert(key, value);
        }
    }
    sorted.reset();
    Some(sorted)
}

/// Whether the release of a call's arguments would run PHP code.
fn arguments_run_code(window: &[Option<Value>]) -> bool {
    let held: smallvec::SmallVec<[&Value; 8]> = window.iter().flatten().collect();
    phera_value::releases_run_code(&held)
}
