//! Built-ins whose callbacks run on the interpreter's own frame stack.
//!
//! ```php
//! $names = array_map(fn ($user) => $user->name, $users);
//! $active = array_filter($users, fn ($user) => $user->active);
//! $total = array_reduce($orders, fn ($sum, $order) => $sum + $order->total, 0);
//! ```
//!
//! An async built-in awaits a callback per element: a prepared call, a
//! callback window, a fresh run of the interpreter loop and a future for
//! each step, about 2,000 machine instructions before the callback does
//! anything. Here the built-in is a state instead ([`NativeLoop`], on a
//! stack in the `CallStack`): it enters its callback as an ordinary PHP
//! frame, marked as returning to the built-in, and the interpreter goes on
//! in the same loop. When that frame returns, the value goes to the state's
//! next step ([`Vm::continue_native_loop`]), which enters the next callback
//! or writes the built-in's result to the register its call returns to. A
//! closure written in PHP is entered the way the interpreter loop enters
//! `$f($value)`, and its plain return is made in the loop.
//!
//! So far `array_map` over one or two arrays, `array_filter` with a
//! callback, `array_reduce`, `array_find` and its like, `array_walk` over an
//! array, and `usort`, `uasort` and `uksort` (whose sort asks for one
//! comparison at a time, `calls::native_sorts`), each with a callable that
//! is PHP code and takes its parameters by value (`array_walk`'s first may be
//! by reference). `calls::native_loop_starts` says which calls those are. Everything else (a class the autoloader has yet to load, a
//! generator, a by-reference parameter, named arguments, pending error
//! handlers) takes the async path as before. What happens between two
//! callbacks is in `calls::native_loop_steps`, how the interpreter loop goes
//! from one to the next in `calls::native_loop_returns`. PHP code that is due
//! between two callbacks runs first ([`Vm::delay_native_loop`]). An exception
//! from a callback unwinds its frame and drops the state
//! ([`Vm::abandon_native_loop`]); the built-in's frame in a trace comes from
//! the callback site pushed while it runs, as before.
//!
//! `$attribute->newInstance()` is a loop of one step, the attribute's
//! constructor (`calls::native_attributes`). The autoloaders that are asked
//! for a class run the same way (`calls::class_loads`).
//!
//! An extension's built-in takes the same road when it comes as a
//! `CallbackLoop` (`preg_replace_callback`, see
//! `calls::native_extension_loops`): the state is the extension's, and the
//! VM enters the callbacks it asks for.

use phera_value::Shared;

use phera_bytecode::Reg;
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, PhpArray, Value};

use crate::Vm;
use crate::autoload::RequiredDeclaration;
use crate::calls::call_state::Callee;
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::class_loads::ClassLoad;
use crate::calls::execution_loop::BatchExit;
use crate::calls::native_loop_starts::loop_arguments;
use crate::calls::native_loop_steps::{LoopTurn, Walk, is_nan, next_comparison};
use crate::calls::native_sorts::NativeSort;
use crate::error_traces::NativeCaller;

/// A built-in in the middle of its callbacks.
pub(crate) struct NativeLoop {
    /// The call stack's depth while a callback of this built-in runs: the
    /// depth of the callback's frame.
    pub(super) depth: usize,
    /// The register of the built-in's caller that gets the result.
    pub(super) destination: Reg,
    pub(super) kind: Kind,
    pub(super) callee: Callee,
    pub(super) origin: ArgumentOrigin,
    pub(super) input: Shared<PhpArray>,
    /// The slot of the element whose callback runs (`None` once `input` is
    /// exhausted in a two-array `array_map`).
    pub(super) position: Option<usize>,
    /// Second array and cursor for two-array `array_map($fn, $a, $b)`.
    pub(super) second: Option<(Shared<PhpArray>, Option<usize>)>,
    /// What `array_map` and `array_filter` build, sized from the input.
    pub(super) result: PhpArray,
    /// What `array_reduce` carries from one callback to the next, and what
    /// `array_find` and its like answer.
    pub(super) carry: Value,
    /// A user sort's own state.
    pub(super) sort: Option<Box<NativeSort>>,
    /// An `array_walk`'s own state.
    pub(super) walk: Option<Box<Walk>>,
    /// Or an extension's built-in, with its own state.
    pub(super) extension: Option<Box<ExtensionLoop>>,
    /// Or a class that autoloaders are asked for.
    pub(super) load: Option<Box<ClassLoad>>,
    /// The prepared call of the callback has an object for a `string`
    /// parameter: its `__toString()` runs with the pending callbacks.
    pub(super) converts_arguments: bool,
    /// What to do once the PHP code that comes first has run: a destructor
    /// of what the callback released, or the error handler for a warning of
    /// the built-in (`Vm::delay_native_loop`).
    pub(super) delayed: Option<Box<LoopTurn>>,
    /// Set while the callback runs in a frame the interpreter loop entered.
    pub(super) repeat: Option<Repeat>,
}

/// What stays the same from one callback in a frame to the next, so that
/// `Machine::leave_to_native_loop` asks it once. Only for a callback that
/// returns by value.
#[derive(Clone, Copy)]
pub(super) struct Repeat {
    /// Where the frame's parameters start.
    pub(super) base: usize,
    pub(super) parameters: usize,
    /// How many arguments the built-in passes.
    pub(super) arguments: usize,
    /// Whether a parameter has a type, which each argument has to fit.
    pub(super) typed: bool,
    /// Whether `calls::callback_bodies` runs the body.
    pub(super) short: bool,
    /// The registers of its window, and the surplus arguments above it.
    pub(super) window: usize,
    pub(super) surplus: usize,
    /// The types the callback may return without a closer look.
    pub(super) returns: Option<phera_bytecode::TypeMask>,
    /// Whether captured variables have to be written again.
    pub(super) captures: bool,
}

impl Repeat {
    /// The register of argument `index`.
    #[inline(always)]
    pub(super) fn place(&self, index: usize) -> usize {
        match index < self.parameters {
            true => self.base + index,
            false => self.base + self.window + index - self.parameters,
        }
    }
}

/// An extension's built-in in a native loop (`calls::native_extension_loops`).
pub(super) struct ExtensionLoop {
    /// Its state; `None` only while its step runs.
    pub(super) state: Option<Box<dyn phera_extension_api::CallbackLoop>>,
    /// Its callbacks, resolved, by the numbers its steps give them, and
    /// the number of the one in the native loop's `callee`. `None` when
    /// that is a method it asked for by name.
    pub(super) callees: Vec<Callee>,
    pub(super) current: Option<usize>,
    /// What it asked for that the pending callbacks have to do.
    pub(super) wants: Option<Wanted>,
}

/// What an extension's built-in waits for.
pub(super) enum Wanted {
    /// This object as a string (`LoopStep::Stringify`).
    Text(Value),
    /// The result of a method that does not run as an ordinary frame: a
    /// generator, or one that is nested too deep.
    Method(Box<Callee>),
    /// The rest of the built-in (`LoopStep::View`).
    View(Box<phera_extension_api::PropertyViewRequest>),
}

impl NativeLoop {
    /// A loop without elements of its own: one call of `callee`, or an
    /// extension's.
    pub(super) fn new(depth: usize, destination: Reg, kind: Kind, callee: Callee) -> Self {
        Self {
            depth,
            destination,
            kind,
            origin: callee.argument_binding.origin(ArgumentOrigin::Callback),
            callee,
            input: PhpArray::empty_rc(),
            position: None,
            second: None,
            result: PhpArray::new(),
            carry: Value::Null,
            sort: None,
            walk: None,
            extension: None,
            load: None,
            converts_arguments: false,
            delayed: None,
            repeat: None,
        }
    }
}

/// Which built-in, and for `array_filter` what its callback is given.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Map,
    Map2,
    Filter(FilterArguments),
    Reduce,
    Search(Search),
    /// `array_walk` over an array (`walk`).
    Walk,
    /// A built-in whose own state decides each callback: a user sort
    /// (`sort`) or an extension's built-in (`extension`).
    Stepped,
    /// `call_user_func` and `call_user_func_array`: one callback, whose
    /// value is the result.
    Forward,
    /// `$attribute->newInstance()`: one call of a constructor, whose object
    /// (`carry`) is the result (`calls::native_attributes`).
    Construct,
    /// No built-in, but the autoloaders that are asked for a class
    /// (`load`, see `calls::class_loads`). It has no callback site.
    Load,
}

/// `array_filter`'s mode: the value, the key (`ARRAY_FILTER_USE_KEY`) or
/// both (`ARRAY_FILTER_USE_BOTH`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FilterArguments {
    Value,
    Key,
    Both,
}

/// What `array_find` and its like look for in the callback's answers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Search {
    /// `array_find`: the first value the callback accepts, or null.
    Value,
    /// `array_find_key`: its key, or null.
    Key,
    /// `array_any`: whether there is one.
    Any,
    /// `array_all`: whether the callback accepts every element.
    All,
}

impl Search {
    pub(super) fn of(name: &str) -> Option<Self> {
        match name {
            "array_find" => Some(Self::Value),
            "array_find_key" => Some(Self::Key),
            "array_any" => Some(Self::Any),
            "array_all" => Some(Self::All),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Value => "array_find",
            Self::Key => "array_find_key",
            Self::Any => "array_any",
            Self::All => "array_all",
        }
    }

    /// The answer when no element decided it.
    pub(super) fn undecided(self) -> Value {
        match self {
            Self::Value | Self::Key => Value::Null,
            Self::Any => Value::Bool(false),
            Self::All => Value::Bool(true),
        }
    }
}

impl Vm {
    /// `Call` of `call_user_func` or, with `spread`, `call_user_func_array` as
    /// a built-in, which has its own frame in a trace. That is how PHP calls it
    /// from a namespace (`call_user_func($callback, 1)` may mean
    /// `App\call_user_func`), or with a spread or named argument.
    #[inline(never)]
    pub(crate) fn start_forwarded_call(
        &mut self,
        destination: Reg,
        spread: bool,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let call = *self.call_stack.top_call()?;
        let plain = call.is_plain()
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty)
            && self.error_handlers.pending.is_empty();
        if !plain {
            return Ok(None);
        }
        let sent = call.sent as usize;
        let [Some(callback), values @ ..] = &self.registers.values(call.base(), sent)[..] else {
            return Ok(None);
        };
        if !self.callable_ready_for_loop(callback) || self.call_stack.nests_too_deep(&self.code) {
            return Ok(None);
        }
        let mut arguments = smallvec::SmallVec::<[Value; 4]>::new();
        if spread {
            let [Some(Value::Array(array))] = values else {
                return Ok(None);
            };
            if array.keys().any(|key| !matches!(key, ArrayKey::Int(_))) {
                return Ok(None);
            }
            arguments.extend(array.values().map(|value| value.deref().clone()));
        } else {
            for value in values {
                let Some(value) = value else {
                    return Ok(None);
                };
                arguments.push(value.deref().clone());
            }
        }
        // A `string` parameter may have to run `__toString()` first.
        if arguments.iter().any(Self::has_string_conversion) {
            return Ok(None);
        }
        let callback = callback.clone();
        let Ok(callee) = self.resolve_callable(&callback) else {
            return Ok(None);
        };
        if !self.callback_runs_on_the_frame_stack(&callee) {
            return Ok(None);
        }
        let name = if spread {
            "call_user_func_array"
        } else {
            "call_user_func"
        };
        self.forward_call_to(destination, call, callee, &mut arguments, |arguments| {
            NativeCaller::Function { name, arguments }
        })
    }

    /// `Call` of `$closure->call($object, ...)`: one call of a copy of the
    /// closure bound to the object, with the static variables of the
    /// original, from inside the method.
    #[inline(never)]
    pub(crate) fn start_bound_call(
        &mut self,
        destination: Reg,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        use crate::calls::call_state::CallTarget;
        use crate::classes::MethodBody;
        use crate::closure_methods::ClosureMethod;
        let call = *self.call_stack.top_call()?;
        let plain = call.is_plain()
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty)
            && self.error_handlers.pending.is_empty();
        let closure = match self.call_stack.top_callee().map(|callee| &callee.target) {
            Some(CallTarget::Method { method, context })
                if plain && matches!(method.body, MethodBody::Closure(ClosureMethod::Call)) =>
            {
                context.receiver.clone()
            }
            _ => None,
        };
        let Some(closure) = closure else {
            return Ok(None);
        };
        let sent = call.sent as usize;
        let [Some(Value::Object(object)), values @ ..] =
            &self.registers.values(call.base(), sent)[..]
        else {
            return Ok(None);
        };
        let mut arguments = smallvec::SmallVec::<[Value; 4]>::new();
        for value in values {
            let Some(value) = value else {
                return Ok(None);
            };
            arguments.push(value.deref().clone());
        }
        if self.call_stack.nests_too_deep(&self.code)
            || arguments.iter().any(Self::has_string_conversion)
        {
            return Ok(None);
        }
        // Whatever PHP warns about is left to the general call.
        let state = {
            let native = closure.native.borrow();
            let original = native
                .as_ref()
                .and_then(|state| state.downcast_ref::<crate::closures::ClosureState>());
            original.and_then(|original| {
                let scope = self.classes.for_object(object)?;
                let receiver = Some(object.clone());
                crate::closure_binding::bound_state(
                    (&self.code, &self.classes, &self.class_states),
                    original,
                    (receiver, Some(scope)),
                )
                .ok()
                .map(|mut state| {
                    state.statics = original.statics.clone();
                    state
                })
            })
        };
        let Some(state) = state else {
            return Ok(None);
        };
        if state.user_function().is_some_and(|function| {
            self.code.function(function).is_generator
                || !self.code.facts(function).takes_values_only()
        }) {
            return Ok(None);
        }
        let bound = crate::closures::unnumbered(&self.classes, state)
            .map(Value::Object)
            .ok_or_else(|| internal_error!("Closure class"))?;
        let callee = self.resolve_callable(&bound)?;
        if !self.callback_runs_on_the_frame_stack(&callee) {
            return Ok(None);
        }
        self.forward_call_to(destination, call, callee, &mut arguments, |arguments| {
            NativeCaller::Method {
                name: "Closure->call",
                object: closure,
                arguments,
                declaration: None,
            }
        })
    }

    /// Takes over `call`, a built-in's that makes one call of `callee`,
    /// with `site` as its frame in traces, and enters the callee.
    fn forward_call_to(
        &mut self,
        destination: Reg,
        call: crate::calls::prepared_call::PreparedCall,
        callee: Callee,
        arguments: &mut [Value],
        site: impl FnOnce(Vec<Value>) -> NativeCaller,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let mut retained = self.call_stack.native_arguments();
        for index in 0..call.sent as usize {
            retained.push(self.registers.take(call.base() + index));
        }
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        self.push_native_callback(site(retained));
        let depth = self.call_stack.depth() + 1;
        self.call_stack.native_loops.push(NativeLoop::new(
            depth,
            destination,
            Kind::Forward,
            callee,
        ));
        if let Err(error) = self.enter_loop_callback_with(arguments) {
            return Err(self.end_failed_loop(error));
        }
        Ok(Some(None))
    }

    /// Runs `array_map` over 1 or 2 arrays synchronously when the callback is a
    /// plain synchronous native function (e.g. `strtolower`, `trim`, `intval`)
    /// and every element matches its parameter types without coercion or error
    /// handlers.
    pub(super) fn try_sync_native_array_map(
        &mut self,
        callee: &Callee,
        first: &Shared<PhpArray>,
        second: Option<&Shared<PhpArray>>,
        destination: Reg,
        call: crate::calls::prepared_call::PreparedCall,
    ) -> Result<Option<Option<BatchExit>>, NativeError> {
        let crate::calls::call_state::CallTarget::Native(id) = callee.target else {
            return Ok(None);
        };
        // The general path looks at each callback
        // (`Vm::observe_native_callback`).
        if self.tracking_prefix() {
            return Ok(None);
        }
        let entry = self.native_entry(id)?;
        let Some(handler) = entry.handler.sync_body() else {
            return Ok(None);
        };
        if (self.error_handlers.error.is_some() && !is_infallible_sync_callback(entry.name))
            || self.output_writer.buffers.pending.is_some()
            || self.registry.object_handler(entry.name).is_some()
            || entry.params.iter().any(|param| param.by_ref)
        {
            return Ok(None);
        }
        let arity = if second.is_some() { 2 } else { 1 };
        // Pre-validate every row against the sync signature so any coercion,
        // object handler, or argument-count mismatch stays on the general path.
        let required = entry.params.iter().filter(|param| !param.optional).count();
        if arity < required
            || (arity > entry.params.len() && !entry.params.iter().any(|p| p.variadic))
        {
            return Ok(None);
        }
        match second {
            None => {
                for (_, value) in first.iter() {
                    if value.is_reference()
                        || matches!(value, Value::Object(_))
                        || !crate::calls::native_signature::accepts(
                            entry.params,
                            &[Some(value.clone())],
                        )
                    {
                        return Ok(None);
                    }
                }
            }
            Some(second) => {
                let len = first.len().max(second.len());
                let mut left = first.iter();
                let mut right = second.iter();
                for _ in 0..len {
                    let a = left.next().map(|(_, v)| v).unwrap_or(&Value::Null);
                    let b = right.next().map(|(_, v)| v).unwrap_or(&Value::Null);
                    if a.is_reference()
                        || b.is_reference()
                        || matches!(a, Value::Object(_))
                        || matches!(b, Value::Object(_))
                        || !crate::calls::native_signature::accepts(
                            entry.params,
                            &[Some(a.clone()), Some(b.clone())],
                        )
                    {
                        return Ok(None);
                    }
                }
            }
        }
        // Take over the prepared call and push the array_map trace site.
        let sent = call.sent as usize;
        let mut call_args = self.call_stack.native_arguments();
        for i in 0..sent {
            call_args.push(self.registers.take(call.base() + i));
        }
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        self.push_native_callback(NativeCaller::ArrayMap(call_args));

        let len = first.len().max(second.map_or(0, |s| s.len()));
        let mut result = PhpArray::with_capacity(len);
        let outcome: Result<(), NativeError> = match second {
            None => {
                let mut err = None;
                for (key, value) in first.iter() {
                    let arg = [value.clone()];
                    let previous_class = self.native_called_class.take();
                    let previous_view = self.native_view_depth.replace(self.call_stack.depth());
                    let mapped = handler.call(self, &arg);
                    self.native_view_depth = previous_view;
                    self.native_called_class = previous_class;
                    match mapped {
                        Ok(mapped) => {
                            result.insert(key, mapped);
                        }
                        Err(error) => {
                            self.record_native_failure(
                                &error,
                                crate::calls::native_frames::NativeFrame::Function(entry.name),
                                &arg,
                            );
                            err = Some(error);
                            break;
                        }
                    }
                }
                err.map_or(Ok(()), Err)
            }
            Some(second) => {
                let mut left = first.iter();
                let mut right = second.iter();
                let mut err = None;
                for _ in 0..len {
                    let a = left.next().map(|(_, v)| v.clone()).unwrap_or_default();
                    let b = right.next().map(|(_, v)| v.clone()).unwrap_or_default();
                    let args = [a, b];
                    let previous_class = self.native_called_class.take();
                    let previous_view = self.native_view_depth.replace(self.call_stack.depth());
                    let mapped = handler.call(self, &args);
                    self.native_view_depth = previous_view;
                    self.native_called_class = previous_class;
                    match mapped {
                        Ok(mapped) => {
                            if let Err(error) = result.push(mapped) {
                                err = Some(error.into());
                                break;
                            }
                        }
                        Err(error) => {
                            self.record_native_failure(
                                &error,
                                crate::calls::native_frames::NativeFrame::Function(entry.name),
                                &args,
                            );
                            err = Some(error);
                            break;
                        }
                    }
                }
                err.map_or(Ok(()), Err)
            }
        };
        if let Some(crate::error_traces::NativeCallbackSite {
            native: NativeCaller::ArrayMap(arguments),
            ..
        }) = self.native_callback_sites.pop()
        {
            if let Err(error) = &outcome {
                self.record_native_failure(
                    error,
                    crate::calls::native_frames::NativeFrame::Function("array_map"),
                    &arguments,
                );
            }
            self.call_stack.recycle_native_arguments(arguments);
        }
        outcome?;
        self.set(destination, Value::Array(Shared::new(result)));
        Ok(Some(None))
    }

    /// What the interpreter loop left to do for the innermost native loop.
    pub(crate) fn continue_native_loop(&mut self, turn: LoopTurn) -> Result<(), NativeError> {
        // PHP runs a destructor before the built-in goes on.
        if self.destructors_due() {
            self.delay_native_loop(turn);
            return Ok(());
        }
        self.take_loop_turn(turn)
    }

    /// Does the next step of the innermost native loop, or the rest of it.
    pub(super) fn take_loop_turn(&mut self, turn: LoopTurn) -> Result<(), NativeError> {
        match turn {
            LoopTurn::Returned(value) => self.resume_native_loop(value),
            LoopTurn::ResumeSort => {
                let state = self
                    .call_stack
                    .native_loops
                    .last_mut()
                    .ok_or_else(|| internal_error!("native loop sort"))?;
                let turn = state.arguments();
                self.take_loop_turn(turn.into())
            }
            LoopTurn::Call(arguments) => self.enter_loop_callback(arguments),
            LoopTurn::Finished => self.finish_native_loop(),
            LoopTurn::Failed(error) => Err(self.fail_native_loop(error)),
        }
    }

    /// A callback of a native loop returned `value`: its next step.
    #[inline(never)]
    fn resume_native_loop(&mut self, value: Value) -> Result<(), NativeError> {
        let depth = self.call_stack.depth();
        let Some(state) = self.call_stack.native_loops.last_mut() else {
            return Err(internal_error!("native loop"));
        };
        if state.depth != depth + 1 {
            return Err(internal_error!("native loop depth"));
        }
        if state.extension.is_some() {
            return self.resume_extension_loop(value);
        }
        if state.load.is_some() {
            // PHP lets go of what an autoloader returned before the load
            // goes on.
            drop(value);
            if self.destructors_due() || self.generator_releases_pending() {
                self.delay_native_loop(LoopTurn::Returned(Value::Null));
                return Ok(());
            }
            return self.call_next_loader();
        }
        let queued = self.error_handlers.pending.len();
        // A comparison's result can warn or be deprecated, for which the
        // sort needs the whole VM.
        let turn = if let Some(mut sort) = state.sort.take() {
            let again = sort.answered(&value.deref().clone(), self);
            let state = self
                .call_stack
                .native_loops
                .last_mut()
                .ok_or_else(|| internal_error!("native loop sort"))?;
            let sort = state.sort.insert(sort);
            // Polling can finish the sort and replace the caller's array.
            // A warning handler must see the original, and if it throws,
            // abandon() must still have a pending comparison to finish.
            if again.is_none() && self.error_handlers.pending.len() > queued {
                self.delay_native_loop(LoopTurn::ResumeSort);
                return Ok(());
            }
            next_comparison(sort, again)
        } else {
            let nan = matches!(state.kind, Kind::Filter(_) | Kind::Search(_)) && is_nan(&value);
            let turn = state.advance(value, &mut self.state);
            if nan {
                self.warn("unexpected NAN value was coerced to bool".into());
            }
            turn
        };
        if self.error_handlers.pending.len() > queued {
            self.delay_native_loop(turn.into());
            return Ok(());
        }
        self.take_loop_turn(turn.into())
    }

    /// Has the innermost native loop go on with `turn` after the PHP code
    /// that is due now, which runs from inside the built-in: with the
    /// built-in as the innermost frame of a trace.
    #[cold]
    #[inline(never)]
    pub(super) fn delay_native_loop(&mut self, turn: LoopTurn) {
        if let Some(state) = self.call_stack.native_loops.last_mut() {
            state.delayed = Some(Box::new(turn));
            self.pending_callbacks = true;
        }
    }

    /// The innermost native loop is done: its caller's register gets the
    /// result.
    fn finish_native_loop(&mut self) -> Result<(), NativeError> {
        let Some(state) = self.call_stack.native_loops.pop() else {
            return Err(internal_error!("native loop"));
        };
        let destination = state.destination;
        // Before the built-in's arguments: a bound copy of a closure lets go
        // of its `$this` first.
        let result = state.into_result();
        self.finish_native_loop_site();
        self.store_result(destination, result);
        Ok(())
    }

    /// The built-in of the innermost native loop throws `error` itself.
    #[cold]
    #[inline(never)]
    fn fail_native_loop(&mut self, error: NativeError) -> NativeError {
        self.record_loop_failure(&error);
        self.call_stack.native_loops.pop();
        self.finish_native_loop_site();
        error
    }

    /// An exception left the callback frame of the innermost native loop:
    /// the built-in ends with it. The answer is the class declaration that
    /// waited for an autoloader and needs its class.
    #[cold]
    #[inline(never)]
    pub(crate) fn abandon_native_loop(&mut self) -> Option<RequiredDeclaration> {
        let mut state = self.call_stack.native_loops.pop()?;
        if let Some(load) = &state.load {
            return self.abandon_class_load(load);
        }
        state.abandon(&mut self.state);
        let extension = state.extension.take();
        if let Some(mut state) = extension.and_then(|extension| extension.state) {
            state.abandon(self);
        }
        drop(state);
        self.finish_native_loop_site();
        None
    }

    /// Takes the built-in out of traces again.
    pub(super) fn finish_native_loop_site(&mut self) {
        if let Some(arguments) = self.native_callback_sites.pop().and_then(loop_arguments) {
            self.call_stack.recycle_native_arguments(arguments);
        }
    }
}

/// Synchronous built-ins that never emit warnings or invoke user callbacks for
/// already-type-checked non-object scalar/array arguments, so they may run in
/// one tight loop even while a PHP error handler is installed.
fn is_infallible_sync_callback(name: &str) -> bool {
    matches!(
        name,
        "strtolower"
            | "strtoupper"
            | "trim"
            | "ltrim"
            | "rtrim"
            | "strlen"
            | "strval"
            | "intval"
            | "floatval"
            | "boolval"
            | "ucfirst"
            | "lcfirst"
            | "rawurlencode"
            | "rawurldecode"
            | "urlencode"
            | "urldecode"
            | "base64_encode"
            | "md5"
            | "sha1"
            | "crc32"
            | "bin2hex"
            | "stripslashes"
            | "addslashes"
            | "nl2br"
            | "strip_tags"
            | "array_values"
            | "array_keys"
            | "count"
            | "is_string"
            | "is_int"
            | "is_array"
            | "is_null"
            | "is_bool"
            | "is_float"
            | "is_numeric"
            | "gettype"
            | "get_debug_type"
            | "basename"
            | "dirname"
            | "ord"
            | "abs"
            | "ceil"
            | "floor"
            | "dechex"
            | "strrev"
            | "preg_quote"
    )
}

impl Vm {
    /// Whether `callback` can be resolved without running the autoloader
    /// or raising the deprecation of a `Class::method` in an array. A
    /// class name must be that of a class the request already has.
    pub(super) fn callable_ready_for_loop(&self, callback: &Value) -> bool {
        match callback {
            Value::Object(_) => true,
            Value::InternedStr(_) | Value::String(_) => {
                let name = callback.as_str_bytes().unwrap_or_default();
                match std::str::from_utf8(name).map(|name| name.split_once("::")) {
                    Ok(None) => true,
                    Ok(Some((class, method))) => self.is_static_callback(class, method),
                    Err(_) => !name.windows(2).any(|pair| pair == b"::"),
                }
            }
            Value::Array(array) => match array.get(&ArrayKey::Int(0)) {
                Some(Value::Object(_)) => {
                    array.len() == 2
                        && array
                            .get(&ArrayKey::Int(1))
                            .and_then(Value::as_str_bytes)
                            .is_some_and(|name| !name.windows(2).any(|pair| pair == b"::"))
                }
                Some(Value::InternedStr(_) | Value::String(_)) => {
                    self.array_method(array).is_some()
                }
                _ => false,
            },
            _ => false,
        }
    }
}
