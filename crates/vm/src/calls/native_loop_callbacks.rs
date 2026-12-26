//! How a native loop enters its callback: as an ordinary PHP frame on the
//! interpreter's frame stack, marked as returning to the built-in.
//!
//! A closure written in PHP is entered the way the interpreter loop enters
//! `$f($value)`: its window with the closure and its captured variables, the
//! arguments where its parameters are, and its frame. Any other callable
//! that runs as PHP code goes through the prepared-call path. What does not
//! run as an ordinary frame (a generator, a by-reference parameter) never
//! starts a native loop (see [`Vm::callback_runs_on_the_frame_stack`]).

use std::rc::Rc;

use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::Vm;
use crate::calls::call_stack::CallStack;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::frame::Frame;
use crate::calls::frame_extras::ArgumentFacts;
use crate::calls::native_loop_steps::LoopArguments;
use crate::calls::prepared_call::CallKind;
use crate::calls::registers::Registers;
use crate::classes::{ClassIndex, ClassTable, Invocation, MethodBody};
use crate::code_table::{CodeTable, FunctionIndex};

/// Borrowed VM/Machine slices needed to push a direct native-loop callback frame.
pub(super) struct DirectLoopEnv<'a> {
    pub(super) code: &'a CodeTable,
    pub(super) classes: &'a ClassTable,
    pub(super) stack: &'a mut CallStack,
    pub(super) registers: &'a mut Registers,
    pub(super) frame_limit: usize,
}

/// Target metadata for a plain PHP function or method callback.
pub(super) struct PhpCallbackTarget {
    pub(super) function: FunctionIndex,
    pub(super) kind: CallKind,
    pub(super) receiver: Option<Rc<Object>>,
    pub(super) called: Option<ClassIndex>,
}

/// Whether `arguments` match a plain PHP function/method/closure directly
/// without coercion, defaults, or reference binding. More arguments than
/// parameters fit too, as `array_filter($items, fn ($item) => ...,
/// ARRAY_FILTER_USE_BOTH)` passes them, when the function has no variadic
/// parameter: the surplus ones go above the window (see [`place_arguments`]).
pub(super) fn callback_arguments_fit_direct(
    env: &DirectLoopEnv<'_>,
    function: FunctionIndex,
    arguments: &[Value],
) -> bool {
    use crate::function_facts::FunctionShape;
    let facts = env.code.facts(function);
    let count = arguments.len();
    let parameters = usize::from(facts.parameters);
    facts.shape == FunctionShape::Plain
        && usize::from(facts.required) <= count
        && (parameters >= count
            || env.code.function(function).argument_layout == phera_bytecode::ArgumentLayout::Fixed)
        && env.stack.depth() < env.frame_limit
        && (0..count.min(parameters))
            .all(|index| facts.takes_value(index) || env.code.takes_reference(function, index))
        && argument_types_fit(env.code, env.classes, function, arguments)
}

/// Whether the parameters' types take `arguments` as they are.
#[inline]
pub(super) fn argument_types_fit(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    arguments: &[Value],
) -> bool {
    let typed = code.facts(function).typed_parameters();
    typed == 0
        || arguments.iter().enumerate().all(|(index, argument)| {
            index >= 64
                || typed & (1 << index) == 0
                || argument_type_fits(code, classes, function, index, &argument.deref())
        })
}

pub(super) fn argument_type_fits(
    code: &CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    index: usize,
    argument: &Value,
) -> bool {
    code.parameter_masks(function)
        .get(index)
        .is_some_and(|mask| mask.intersects(crate::types::own_type(argument)))
        || code
            .function(function)
            .parameters
            .get(index)
            .and_then(|param| param.ty)
            .is_some_and(|declared| {
                crate::class_types::fast_class_type_matches(
                    code, classes, function, declared, argument,
                )
            })
}

/// Direct frame entry for a PHP function or method callback (e.g.
/// `array_map([$this, 'hydrate'], $rows)`), usable from both `Vm` and `Machine`.
pub(super) fn enter_php_callback_direct(
    env: &mut DirectLoopEnv<'_>,
    target: PhpCallbackTarget,
    arguments: &mut [Value],
) -> Option<Frame> {
    if !callback_arguments_fit_direct(env, target.function, arguments) {
        return None;
    }
    let facts = env.code.facts(target.function);
    let count = arguments.len();
    let start = env.registers.len();
    let base = start + target.kind.prefix();
    let window = crate::calls::pending::php_window(env.code, target.function);
    let surplus = place_arguments(
        env.registers,
        usize::from(facts.parameters),
        (base, window),
        arguments,
    );
    if let Some(receiver) = target.receiver {
        env.registers.put_empty(start, Value::Object(receiver));
    }
    let mut frame = Frame::of_kind(target.function, target.kind, base, None);
    if usize::from(facts.parameters) > count {
        frame = frame.with_passed(count);
    }
    frame.mark_native_loop();
    env.stack.push(frame);
    if let Some(called) = target.called
        && Some(called) != facts.class()
    {
        env.stack.set_called(called);
        frame.mark_called();
    }
    record_surplus(env, &mut frame, surplus);
    Some(frame)
}

/// Writes the arguments of a direct entry into the window at `base`: one
/// register per parameter, and the surplus ones after the window's
/// `window` registers, where `ArgumentSlots` puts them for a prepared
/// call. Answers the facts the frame must keep when there are surplus
/// arguments, as `Vm::save_window_arguments` makes them (a function with
/// a fixed layout saves no copy).
pub(super) fn place_arguments(
    registers: &mut Registers,
    parameters: usize,
    (base, window): (usize, usize),
    arguments: &mut [Value],
) -> Option<ArgumentFacts> {
    let count = arguments.len();
    let extra = count.saturating_sub(parameters);
    registers.grow_to(base + window + extra);
    for (index, argument) in arguments.iter_mut().enumerate() {
        let slot = match index < parameters {
            true => base + index,
            false => base + window + index - parameters,
        };
        registers.put_empty(slot, std::mem::take(argument));
    }
    (extra > 0).then_some(ArgumentFacts {
        supplied: Some(count),
        count: Some(count),
        extra,
    })
}

/// Keeps the argument facts of a frame entered with surplus arguments, for
/// `func_get_args()` and traces.
fn record_surplus(env: &mut DirectLoopEnv<'_>, frame: &mut Frame, surplus: Option<ArgumentFacts>) {
    if let Some(arguments) = surplus {
        env.stack.current_extras_mut().arguments = arguments;
        frame.mark_extras();
    }
}

/// Writes a closure's captured variables into their registers, the first
/// at `first`.
#[inline]
pub(super) fn put_captures(
    registers: &mut Registers,
    first: usize,
    closure: &crate::closures::ClosureState,
) {
    for (index, value) in closure.captures.iter().enumerate() {
        if let Some(value) = value {
            registers.put_empty(first + index, crate::fast::duplicate(value));
        }
    }
}

/// Direct single-borrow frame entry for a lexical PHP closure callback,
/// without pushing or popping a temporary `PreparedCall`.
pub(super) fn enter_closure_callback_direct(
    env: &mut DirectLoopEnv<'_>,
    closure: &Rc<Object>,
    arguments: &mut [Value],
) -> Option<Frame> {
    let native = closure.native.borrow();
    let state = native
        .as_ref()
        .and_then(|state| state.downcast_ref::<crate::closures::ClosureState>())?;
    if state.origin != crate::closures::ClosureOrigin::Lexical {
        return None;
    }
    let function = state.callee.user_function()?;
    if !callback_arguments_fit_direct(env, function, arguments) {
        return None;
    }
    let facts = env.code.facts(function);
    let count = arguments.len();
    let start = env.registers.len();
    let base = start + CallKind::Closure.prefix();
    let window = crate::calls::pending::php_window(env.code, function);
    let surplus = place_arguments(
        env.registers,
        usize::from(facts.parameters),
        (base, window),
        arguments,
    );
    env.registers
        .put_empty(start, Value::Object(closure.clone()));
    if let Some(receiver) = state
        .context
        .as_ref()
        .and_then(|context| context.receiver.clone())
    {
        env.registers.put_empty(start + 1, Value::Object(receiver));
    }
    put_captures(env.registers, base + usize::from(facts.parameters), state);
    let mut frame = Frame::of_kind(function, CallKind::Closure, base, None);
    if usize::from(facts.parameters) > count {
        frame = frame.with_passed(count);
    }
    frame.mark_native_loop();
    env.stack.push(frame);
    record_surplus(env, &mut frame, surplus);
    Some(frame)
}

/// Direct entry for the callback of the innermost native loop.
pub(super) fn enter_loop_target(
    env: &mut DirectLoopEnv<'_>,
    arguments: &mut [Value],
) -> Option<Frame> {
    // The entry needs the whole call stack, which has the loop: its target
    // is lent out meanwhile, not copied.
    let lent = CallTarget::User(FunctionIndex(u32::MAX));
    let loops = &mut env.stack.native_loops;
    let target = std::mem::replace(&mut loops.last_mut()?.callee.target, lent);
    let entered = try_enter_direct_target(env, &target, arguments);
    if let Some(state) = env.stack.native_loops.last_mut() {
        state.callee.target = target;
    }
    entered
}

/// Direct entry for any loop-eligible PHP target (`Closure`, `User`, `Method`),
/// returning the pushed `Frame` on success or `None` with nothing mutated.
fn try_enter_direct_target(
    env: &mut DirectLoopEnv<'_>,
    target: &CallTarget,
    arguments: &mut [Value],
) -> Option<Frame> {
    match target {
        CallTarget::Closure(closure) => enter_closure_callback_direct(env, closure, arguments),
        CallTarget::User(function) => enter_php_callback_direct(
            env,
            PhpCallbackTarget {
                function: *function,
                kind: CallKind::Function,
                receiver: None,
                called: None,
            },
            arguments,
        ),
        CallTarget::Method { method, context } => {
            let MethodBody::User(function) = method.body else {
                return None;
            };
            if context.invocation != Invocation::Method {
                return None;
            }
            let receiver = context.receiver.clone();
            let called = receiver.is_none().then_some(context.called.index);
            enter_php_callback_direct(
                env,
                PhpCallbackTarget {
                    function,
                    kind: CallKind::Method,
                    receiver,
                    called,
                },
                arguments,
            )
        }
        _ => None,
    }
}

/// Whether `function` runs as an ordinary frame when a built-in calls it: it
/// is no generator and takes every parameter by value.
pub(super) fn by_value_code(code: &CodeTable, function: FunctionIndex) -> bool {
    !code.function(function).is_generator && code.facts(function).takes_values_only()
}

/// The same for a function that takes its first parameter by reference and
/// the others by value.
pub(super) fn walks_by_reference(code: &CodeTable, function: FunctionIndex) -> bool {
    !code.function(function).is_generator
        && code.facts(function).takes_values_after_first()
        && code.takes_reference(function, 0)
}

/// The PHP function a callback runs, if it is one.
fn callback_function(callee: &Callee) -> Option<FunctionIndex> {
    match &callee.target {
        CallTarget::User(function) => Some(*function),
        CallTarget::Method { method, .. } => match method.body {
            MethodBody::User(function) => Some(function),
            _ => None,
        },
        CallTarget::Closure(object) => crate::closures::closure_function(object),
        _ => None,
    }
}

impl Vm {
    /// Whether `callee` is PHP code that runs as an ordinary frame: not a
    /// generator, every parameter taken by value. Inspected directly without
    /// cloning `Callee` or touching the register/call stacks.
    pub(super) fn callback_runs_on_the_frame_stack(&self, callee: &Callee) -> bool {
        callback_function(callee).is_some_and(|function| by_value_code(&self.code, function))
    }

    /// Whether `callee` is such code but for its first parameter, which it
    /// takes by reference.
    pub(super) fn callback_takes_a_reference(&self, callee: &Callee) -> bool {
        callback_function(callee).is_some_and(|function| walks_by_reference(&self.code, function))
    }

    /// Enters the callback with `arguments`. When that fails (an argument
    /// the callback's type refuses), the built-in ends with the error.
    pub(super) fn enter_loop_callback(
        &mut self,
        mut arguments: LoopArguments,
    ) -> Result<(), NativeError> {
        self.enter_loop_callback_with(arguments.as_mut_slice())
            .map_err(|error| self.end_failed_loop(error))
    }

    /// Ends the innermost native loop with `error`, which gets its trace
    /// while the built-in is still in it.
    #[cold]
    #[inline(never)]
    pub(super) fn end_failed_loop(&mut self, error: NativeError) -> NativeError {
        let error = self.materialize_error(error);
        self.abandon_native_loop();
        error
    }

    /// Enters the callback with any number of arguments, which are moved out.
    pub(super) fn enter_loop_callback_with(
        &mut self,
        arguments: &mut [Value],
    ) -> Result<(), NativeError> {
        let Some(state) = self.call_stack.native_loops.last() else {
            return Err(internal_error!("native loop"));
        };
        let origin = state.origin;
        let mut env = DirectLoopEnv {
            code: &self.code,
            classes: &self.classes,
            stack: &mut self.call_stack,
            registers: &mut self.registers,
            frame_limit: self.frame_limit,
        };
        if let Some(frame) = enter_loop_target(&mut env, arguments) {
            self.code.record_hot_if_enabled(frame.function);
            return Ok(());
        }
        let Some(state) = self.call_stack.native_loops.last() else {
            return Err(internal_error!("native loop"));
        };
        self.prepare_call(state.callee.clone())?;
        for (index, argument) in arguments.iter_mut().enumerate() {
            self.store_sent_value(index, std::mem::take(argument))?;
        }
        match self.with_argument_origin(origin, |vm| vm.enter_prepared_call(None))? {
            crate::calls::call_execution::CallEntry::Php => {}
            crate::calls::call_execution::CallEntry::PrepareArguments => {
                if let Some(state) = self.call_stack.native_loops.last_mut() {
                    state.converts_arguments = true;
                }
                self.pending_callbacks = true;
                return Ok(());
            }
            crate::calls::call_execution::CallEntry::Native => {
                return Err(internal_error!("native loop callback"));
            }
        }
        if let Some(frame) = self.call_stack.current_mut() {
            frame.mark_native_loop();
        }
        Ok(())
    }

    /// Enters the callback whose arguments had to be converted first
    /// (`fn (string $s) => ...` over objects with `__toString()`).
    pub(super) async fn enter_converted_loop_callback(
        &mut self,
        origin: ArgumentOrigin,
    ) -> Result<(), NativeError> {
        self.prepare_call_arguments(origin).await?;
        match self.with_argument_origin(origin, |vm| vm.enter_prepared_call(None))? {
            crate::calls::call_execution::CallEntry::Php => {}
            _ => return Err(internal_error!("converted native loop callback")),
        }
        if let Some(frame) = self.call_stack.current_mut() {
            frame.mark_native_loop();
        }
        Ok(())
    }
}
