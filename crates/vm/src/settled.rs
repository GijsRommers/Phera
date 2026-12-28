//! What the interpreter loop hands to its asynchronous shell although
//! nothing has to be waited for.
//!
//! ```php
//! array_pop($this->stack);                      // a reference to a property
//! $copy->rows = &$this->rows;
//! unset($this->listeners[$event][$priority]);
//! parent::__construct($message, $code);         // of an exception
//! strlen($number);                              // an integer for a string
//! ```
//!
//! The general handlers of these are asynchronous, because a getter, a
//! property hook, `offsetGet()`, `__toString()` or an autoloader can run
//! PHP code on the way, and that code can wait. On an ordinary property of an
//! ordinary object none of that happens. This module looks first. When it
//! finds nothing that could run PHP code, it runs the same handler and it
//! ends at once, inside the loop. That spares the way through the shell, and
//! compiled code below the loop (`crate::aot2::calls`) does not have to hand
//! over its frames.

use phera_value::Shared;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use phera_bytecode::{BinaryOp, CastKind, Instruction, PathBase, Reg, Step};
use phera_extension_api::{
    FunctionEntry, NativeError, NativeFn, NativeMethod, Param, ParamType, SyncBody,
};
use phera_value::{Object, Value};

use crate::access_mode::Missing;
use crate::calls::call_state::CallTarget;
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame_extras::Joined;
use crate::calls::native_signature::{exact_types, native_type};

use crate::classes::property_facts::PropertyFacts;
use crate::classes::{Class, MethodBody};
use crate::fast_values::{append_operand, plain_binary};
use crate::{AccessPath, Vm};

/// A class with any of these can answer a property access with PHP code.
const ANSWERING: PropertyFacts = PropertyFacts::MAGIC_GET
    .with(PropertyFacts::MAGIC_SET)
    .with(PropertyFacts::MAGIC_ISSET)
    .with(PropertyFacts::MAGIC_UNSET)
    .with(PropertyFacts::HOOKS);

/// The end of a future that does not wait.
fn ready<T>(future: impl Future<Output = Result<T, NativeError>>) -> Result<T, NativeError> {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(result) => result,
        Poll::Pending => Err(internal_error!("a settled operation waits")),
    }
}

impl Vm {
    /// [`Self::settle`], if compiled code waits below the loop. Without it
    /// the shell does the work as cheaply, and a look that finds PHP code to
    /// run would only cost time.
    #[inline(always)]
    pub(crate) fn settle_below(
        &mut self,
        exit: BatchExit,
        stop: usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        if self.aot2.nested == 0 {
            return Ok(Some(exit));
        }
        self.settle(exit, stop)
    }

    /// Does what the loop would leave for, if that runs no PHP code.
    /// Otherwise the answer is `exit` again, with nothing done.
    #[cold]
    #[inline(never)]
    pub(crate) fn settle(
        &mut self,
        exit: BatchExit,
        stop: usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        match exit {
            BatchExit::Instruction(instruction) if self.pending_dimension.is_none() => {
                let entered = match instruction {
                    Instruction::Cast {
                        to: CastKind::String,
                        dst,
                        src,
                    } => self.enter_to_string(dst, src, None)?,
                    Instruction::Binary {
                        op: BinaryOp::Concat,
                        dst,
                        lhs,
                        rhs,
                    } => self.enter_join(dst, lhs, rhs)?,
                    Instruction::AssignOp {
                        op: BinaryOp::Concat,
                        local,
                        src,
                    } => self.enter_join(local, local, src)?,
                    _ => false,
                };
                if entered {
                    return Ok(None);
                }
                if !self.is_settled(&instruction)? {
                    return Ok(Some(exit));
                }
                ready(Box::pin(self.dispatch(instruction, stop)))?;
                Ok(None)
            }
            BatchExit::NativeCall(destination) => {
                if self.throwable_is_settled() {
                    if let Some(value) = ready(self.finish_native_window_at(Some(destination)))? {
                        self.set(destination, value);
                    }
                    return Ok(None);
                }
                match self.convert_window()? {
                    Some((entry, body)) => self.run_window(entry, body, destination),
                    None => Ok(Some(exit)),
                }
            }
            exit => Ok(Some(exit)),
        }
    }

    /// Whether the handler of `instruction` finds every value it needs in
    /// place.
    fn is_settled(&mut self, instruction: &Instruction) -> Result<bool, NativeError> {
        use Instruction as I;
        let (path, source) = match *instruction {
            I::SendPath { path } | I::MakeReference { path, .. } | I::UnsetPath { path } => {
                (path, None)
            }
            I::BindReference { path, .. } => (path, None),
            I::AssignPathFromLocal { path, src, .. }
            | I::AssignPath { path, src }
            | I::AssignProp { path, src, .. } => (path, Some(src)),
            _ => return Ok(false),
        };
        // A declared type can ask an object for its text.
        if source.is_some_and(|src| Self::has_string_conversion(&self.raw_local(src))) {
            return Ok(false);
        }
        let place = self.path(path)?;
        self.is_in_storage(&place)
    }

    /// Whether every step of a path is an ordinary property or an element of
    /// an array.
    fn is_in_storage(&mut self, place: &AccessPath) -> Result<bool, NativeError> {
        let mut at = match place.base()? {
            PathBase::Register(register) => self.read_root(register, Missing::Silent),
            PathBase::This { .. } => match self.current().and_then(|frame| frame.this().cloned()) {
                Some(object) => Value::Object(object),
                None => return Ok(false),
            },
            _ => return Ok(false),
        };
        for step in place.steps()? {
            at = match (at, step) {
                (Value::Object(object), Step::Property(_) | Step::DynamicProperty(_)) => {
                    match self.stored_property(&object, step)? {
                        Some(value) => value,
                        None => return Ok(false),
                    }
                }
                (Value::Array(array), Step::Index(key)) => {
                    let key = match self.read_root(key, Missing::Silent) {
                        key @ (Value::Int(_) | Value::InternedStr(_) | Value::String(_)) => key,
                        _ => return Ok(false),
                    };
                    let Ok(key) = phera_value::ArrayKey::from_value(&key) else {
                        return Ok(false);
                    };
                    array
                        .get(&key)
                        .map_or(Value::Null, |value| value.deref().clone())
                }
                (Value::Null, Step::Index(_)) | (Value::Array(_) | Value::Null, Step::Append) => {
                    Value::Null
                }
                _ => return Ok(false),
            };
        }
        Ok(true)
    }

    /// What an ordinary property holds. `None` for one that needs more than
    /// a look: a magic method, a hook, a lazy object, no value.
    fn stored_property(
        &mut self,
        object: &Shared<Object>,
        step: Step,
    ) -> Result<Option<Value>, NativeError> {
        let Some(property) = self.plain_step(object.clone(), step, ANSWERING)? else {
            return Ok(None);
        };
        Ok(property.stored())
    }

    /// `$text . $object` as the call it is: `__toString()` with a note of
    /// what its result is joined with. That operand stays in its register,
    /// which no PHP code can reach until then.
    fn enter_join(&mut self, dst: Reg, lhs: Reg, rhs: Reg) -> Result<bool, NativeError> {
        let (object, other) = match (self.raw_local(lhs), self.raw_local(rhs)) {
            (Value::Object(_), text) if joins(&text) => (lhs, rhs),
            (text, Value::Object(_)) if joins(&text) => (rhs, lhs),
            _ => return Ok(false),
        };
        // Any function can change a variable of the main script, and a
        // reference is assigned through its declared types.
        let Some(frame) = self.call_stack.current() else {
            return Ok(false);
        };
        let locals = self.code.function(frame.function).locals.len();
        if self.code.facts(frame.function).local().is_none()
            || dst.index() < locals && self.raw_local(dst).is_reference()
        {
            return Ok(false);
        }
        let first = other == lhs;
        self.enter_to_string(dst, object, Some(Joined { other, first }))
    }

    /// The result of a `__toString()` with the operand beside it.
    #[cold]
    #[inline(never)]
    pub(crate) fn join_text(
        &mut self,
        Joined { other, first }: Joined,
        destination: Option<Reg>,
        value: Value,
    ) -> Result<Value, NativeError> {
        let depth = self.call_stack.depth();
        let caller = depth.checked_sub(2).and_then(|at| self.call_stack.at(at));
        let place = caller
            .map(|frame| frame.base() + other.index())
            .ok_or_else(|| internal_error!("text joined without a caller"))?;
        let value = value.deref().clone();
        // `$text .= $object` grows the text where it is. An integer has no
        // room to grow in.
        let grows = first
            && destination == Some(other)
            && matches!(
                self.registers.one(place).as_slice(),
                [Some(Value::String(_) | Value::InternedStr(_))]
            );
        if grows && let Some(mut text) = self.registers.take_defined(place) {
            if append_operand(&mut text, &value) {
                return Ok(text);
            }
            self.registers.put(place, text);
        }
        let joined = match (self.registers.one(place).as_slice(), first) {
            ([Some(text)], true) => plain_binary(BinaryOp::Concat, text, &value),
            ([Some(text)], false) => plain_binary(BinaryOp::Concat, &value, text),
            _ => None,
        };
        joined.ok_or_else(|| internal_error!("text joined with another value"))
    }

    /// `(string) $object` as the call it is.
    fn enter_to_string(
        &mut self,
        destination: Reg,
        source: Reg,
        joined: Option<Joined>,
    ) -> Result<bool, NativeError> {
        let Value::Object(object) = self.read_root(source, Missing::Silent) else {
            return Ok(false);
        };
        if object.lazy().is_some()
            || object
                .class
                .cast(&object, phera_value::ObjectCast::String)
                .is_some()
        {
            return Ok(false);
        }
        let method = object
            .class
            .as_any()
            .downcast_ref::<Class>()
            .and_then(|class| class.magic.as_ref()?.to_string.clone());
        let Some(method) = method else {
            return Ok(false);
        };
        let MethodBody::User(function) = method.body else {
            return Ok(false);
        };
        // The compiler gives every `__toString` the return type `string`.
        let first = self.code.facts(function).unit_first;
        let unit = self.code.unit(first);
        let returns = self.code.function(function).return_type;
        if returns
            .and_then(|ty| unit.types.get(ty.index()))
            .is_none_or(|ty| ty.mask != phera_bytecode::TypeMask::STRING)
        {
            return Ok(false);
        }
        let entered = self.enter_exact_method(function, &object, None, Some(destination))?;
        if entered && joined.is_some() {
            self.call_stack.current_extras_mut().joined = joined;
        }
        Ok(entered)
    }

    /// Whether the prepared call runs a method of `Exception` or `Error` on
    /// arguments that need no conversion with `__toString()`.
    fn throwable_is_settled(&self) -> bool {
        let Some(CallTarget::Method { method, .. }) =
            self.call_stack.top_callee().map(|callee| &callee.target)
        else {
            return false;
        };
        let MethodBody::Native(entry) = &method.body else {
            return false;
        };
        let Some(call) = self.call_stack.last_call() else {
            return false;
        };
        matches!(
            method.declaring.as_str(),
            "Exception" | "Error" | "ErrorException"
        ) && matches!(entry.handler, NativeMethod::Sync(_))
            && call.is_plain()
            && self
                .registers
                .with_arguments(call.base(), call.sent as usize, |slots| {
                    slots
                        .iter()
                        .flatten()
                        .zip(entry.params)
                        .all(|(value, parameter)| {
                            !value.is_object()
                                || matches!(parameter.ty, ParamType::Class(_) | ParamType::Object)
                        })
                })
    }

    /// Converts the scalars in the window of a synchronous native function
    /// to what its parameters take, where PHP does so without a word. The
    /// call then runs as if they had been written that way. The answer is
    /// that function, when every argument is ready for it.
    fn convert_window(&mut self) -> Result<Option<(FunctionEntry, SyncBody)>, NativeError> {
        let Some(CallTarget::Native(id)) =
            self.call_stack.top_callee().map(|callee| &callee.target)
        else {
            return Ok(None);
        };
        let entry = self.native_entry(*id)?;
        let call = *self.call_stack.top_call()?;
        let count = call.sent as usize;
        let variadic = entry.params.last().filter(|last| last.variadic);
        let parameter = |index: usize| entry.params.get(index).or(variadic);
        let named = self.call_stack.top_named();
        if !matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_))
            || self.registry.object_handler(entry.name).is_some()
            || !call.is_plain()
            || named.is_some_and(|named| !named.is_empty())
            || count < entry.min_args()
        {
            return Ok(None);
        }
        let Some(body) = entry.handler.sync_body() else {
            return Ok(None);
        };
        let mut converted = 0;
        let fits = self.registers.with_arguments(call.base(), count, |slots| {
            slots.len() == count
                && slots.iter().enumerate().all(|(index, slot)| {
                    let (Some(value), Some(parameter)) = (slot, parameter(index)) else {
                        return false;
                    };
                    let is_exact = is_exact(value, parameter);
                    converted += usize::from(!is_exact);
                    is_exact || converts_quietly(value, parameter)
                })
        });
        if !fits || converted != 0 && self.call_is_strict(self.argument_origin, call.flags) {
            return Ok(None);
        }
        for index in (0..count).filter(|_| converted != 0) {
            let Some(parameter) = parameter(index).filter(|parameter| !parameter.by_ref) else {
                continue;
            };
            let at = call.base() + index;
            let mut value = self.registers.take(at);
            phera_extension_api::prepare_single_argument(
                entry.name, index, parameter, &mut value, self,
            )?;
            self.registers.put(at, value);
        }
        Ok(Some((entry, body)))
    }

    /// Runs the prepared call of a native function whose arguments are as it
    /// takes them.
    fn run_window(
        &mut self,
        entry: FunctionEntry,
        body: SyncBody,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let call = *self.call_stack.top_call()?;
        let mut arguments = self.call_stack.native_arguments();
        for index in 0..call.sent as usize {
            arguments.extend(self.registers.take_defined(call.base() + index));
        }
        self.call_stack.pop_call()?;
        self.registers.release_prepared(call.start(), call.base());
        let result = self.invoke_sync_function(
            entry.name,
            body,
            &arguments,
            destination,
            ArgumentBinding::Caller,
        );
        self.call_stack.recycle_native_arguments(arguments);
        result
    }
}

/// Whether an argument has the type of its parameter. A variable passed by
/// reference has to hold it already.
fn is_exact(value: &Value, parameter: &Param) -> bool {
    let mut parameter = *parameter;
    let by_ref = std::mem::take(&mut parameter.by_ref);
    parameter.variadic = false;
    let expected = exact_types(&parameter);
    match value {
        Value::Reference(cell) if by_ref => cell
            .try_borrow_mut()
            .is_ok_and(|value| expected.intersects(native_type(&value))),
        Value::Reference(_) => false,
        value => !by_ref && expected.intersects(native_type(value)),
    }
}

/// Whether `.` takes the value without a diagnostic or a setting.
fn joins(value: &Value) -> bool {
    matches!(
        value,
        Value::Int(_) | Value::InternedStr(_) | Value::String(_)
    )
}

/// Whether a scalar becomes what `parameter` takes with no diagnostic.
fn converts_quietly(value: &Value, parameter: &Param) -> bool {
    if parameter.by_ref || parameter.variadic {
        return false;
    }
    match (value, &parameter.ty) {
        (Value::Int(_) | Value::Boolean(_), ParamType::String | ParamType::Float) => true,
        (Value::Double(value), ParamType::String | ParamType::Bool) => value.get().is_finite(),
        (Value::Boolean(_), ParamType::Int) => true,
        (Value::Int(_) | Value::InternedStr(_) | Value::String(_), ParamType::Bool) => true,
        _ => false,
    }
}
