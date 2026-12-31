//! Calling a generator packages its frame, which stays in the generator.
//! Resuming swaps its values onto the stacks until the next yield.
//!
//! ```php
//! function receive() { $reply = yield 'ready'; return $reply; }
//! $task = receive();
//! $task->send('done');
//! ```

mod activation;
mod batch;
pub(crate) mod class;
pub(crate) mod cleanup;
mod delegation;
mod execution;
mod in_place;
pub(crate) mod looped;
mod operations;
mod reflection;
mod resume;
pub(crate) use looped::{MethodCall, Resumed, walk_started};
pub(crate) use operations::local_observation;
use phera_value::{Shared, WeakValue};
pub(crate) mod trace;

use std::rc::{Rc, Weak};

use phera_bytecode::{Instruction, Reg};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::{
    Vm,
    calls::{execution_loop::BatchExit, prepared_call::CallKind},
};
use activation::{Activation, Window};
use delegation::Delegate;
pub(crate) use delegation::not_delegable;

struct Generator {
    /// Its frame, while it is suspended.
    activation: Activation,
    state: State,
    item: Option<Item>,
    largest_key: i64,
    first_yield: bool,
    reference: bool,
    /// Whether its function has a `finally` block, which can have to run
    /// when the generator is released.
    has_finally: bool,
    window: Window,
    /// Whether its body met an instruction between two yields that needs its
    /// frame on the stack (see [`in_place`]).
    needs_frame: bool,
    refused: batch::Refused,
    leaf: Option<WeakValue<Object>>,
    delegator: Delegator,
    releases: cleanup::ReleaseQueue,
    /// The request's object pool: a released generator wakes the
    /// interpreter's destructor check, so that it is closed (and its
    /// variables destructed) before the next instruction.
    pool: Weak<phera_value::ObjectIds>,
    function: crate::code_table::FunctionIndex,
    closure: Option<Shared<Object>>,
}

/// Where a generator is. The registers receive what `yield` and `yield from`
/// evaluate to.
enum State {
    Created,
    /// Stopped between two yields, to go on with its frame on the stack.
    Ready,
    Yielded(Reg),
    Delegating(Reg, Delegate),
    Running,
    Returned(Value),
    Failed,
}

/// Which generator waits in a `yield from` of this one. Several can share
/// it, and then each request walks down from the generator it asked.
enum Delegator {
    None,
    One(WeakValue<Object>),
    Many,
}

/// Released in this order, as PHP does.
#[derive(Clone)]
struct Item {
    value: Value,
    key: Value,
}

/// The fork of a generator the boot made, for [`crate::snapshot`]: `None`
/// when `state` is not a generator's. Each fork resumes its own copy from
/// where the boot left it.
///
/// ```php
/// function lines() { yield 'a'; yield 'b'; }
/// $lines = lines(); $lines->current();
/// Phera\snapshot();
/// $lines->next(); echo $lines->current();   // every request: b
/// ```
pub(crate) fn fork_generator(
    state: &dyn std::any::Any,
    fork: &mut phera_value::Fork<'_>,
    releases: &cleanup::ReleaseQueue,
) -> Option<Result<Box<dyn std::any::Any>, String>> {
    let generator = state.downcast_ref::<Generator>()?;
    Some(
        generator
            .forked(fork, releases.clone())
            .map(|copy| Box::new(copy) as Box<dyn std::any::Any>),
    )
}

impl Generator {
    fn forked(
        &self,
        fork: &mut phera_value::Fork<'_>,
        releases: cleanup::ReleaseQueue,
    ) -> Result<Self, String> {
        let state = match &self.state {
            State::Created => State::Created,
            State::Ready => State::Ready,
            State::Yielded(destination) => State::Yielded(*destination),
            State::Delegating(destination, delegate) => {
                State::Delegating(*destination, delegate.forked(fork)?)
            }
            State::Returned(value) => State::Returned(fork.value(value)),
            State::Failed => State::Failed,
            State::Running => return Err("it is running".into()),
        };
        if self.has_finally {
            fork.ids().expect_close();
        }
        Ok(Generator {
            activation: self.activation.forked(fork)?,
            needs_frame: self.needs_frame,
            refused: batch::Refused::new(),
            releases,
            has_finally: self.has_finally,
            window: self.window,
            pool: Rc::downgrade(fork.ids()),
            function: self.function,
            closure: self.closure.as_ref().map(|closure| fork.object(closure)),
            reference: self.reference,
            state,
            leaf: self
                .leaf
                .as_ref()
                .and_then(WeakValue::upgrade)
                .map(|leaf| Shared::downgrade(&fork.object(&leaf))),
            delegator: Delegator::Many,
            item: self.item.as_ref().map(|item| Item {
                key: fork.value(&item.key),
                value: fork.value(&item.value),
            }),
            first_yield: self.first_yield,
            largest_key: self.largest_key,
        })
    }

    /// `parent` delegates to this generator from now on.
    fn delegated_by(&mut self, parent: &Shared<Object>) {
        self.delegator = match self.delegator {
            Delegator::None => Delegator::One(Shared::downgrade(parent)),
            _ => Delegator::Many,
        };
    }

    /// A `yield from` of `child` has ended: its last element, if it had one,
    /// is this generator's own until the next `yield`.
    ///
    /// ```php
    /// function locks() { yield new Lock; }
    /// function all() { yield from locks(); work(); yield null; }
    /// ```
    ///
    /// The lock is released after `work()`.
    fn keep_last_element_of(&mut self, child: &Object) {
        let last = state(child, |child| {
            matches!(child.state, State::Returned(_)).then(|| child.item.clone())
        });
        if let Ok(Some(last)) = last {
            self.item = last;
        }
    }

    fn delegation_leaf(&self) -> Option<Shared<Object>> {
        if matches!(self.state, State::Delegating(_, Delegate::Generator(_))) {
            self.leaf.as_ref()?.upgrade()
        } else {
            None
        }
    }

    #[inline]
    fn publish(&mut self, key: Option<Value>, value: Value) {
        let key = match key {
            Some(Value::Int(key)) => {
                self.largest_key = self.largest_key.max(key);
                Value::Int(key)
            }
            Some(key) => key,
            None => {
                self.largest_key = self.largest_key.wrapping_add(1);
                Value::Int(self.largest_key)
            }
        };
        match &mut self.item {
            Some(item) => {
                overwrite(&mut item.value, value);
                overwrite(&mut item.key, key);
            }
            None => self.item = Some(Item { key, value }),
        }
    }
}

/// An assignment that calls no drop glue where there is nothing to release,
/// as [`crate::fast::write_slot`] does for a register.
#[inline(always)]
fn overwrite(place: &mut Value, value: Value) {
    if matches!(
        place,
        Value::Null | Value::Boolean(_) | Value::Int(_) | Value::Double(_) | Value::InternedStr(_)
    ) {
        std::mem::forget(std::mem::replace(place, value));
    } else {
        *place = value;
    }
}

fn has_finally(function: &phera_bytecode::Function) -> bool {
    function
        .handlers
        .iter()
        .any(|handler| handler.finally.is_some())
}

/// The generator object for the frame in `activation`, which has not started.
fn create(
    code: &crate::code_table::CodeTable,
    classes: &mut crate::classes::ClassTable,
    releases: &Rc<cleanup::Releases>,
    activation: Activation,
    closure: Option<Shared<Object>>,
) -> Shared<Object> {
    let function = activation.frame.function;
    let body = code.function(function);
    let has_finally = has_finally(body);
    let ids = classes.ids_handle();
    if has_finally {
        ids.expect_close();
    }
    let object = classes.allocate(releases.class.clone());
    *object.native.borrow_mut() = Some(Box::new(Generator {
        activation,
        needs_frame: false,
        refused: batch::Refused::new(),
        has_finally,
        window: Window::of(body),
        releases: Rc::downgrade(releases),
        pool: Rc::downgrade(&ids),
        function,
        closure,
        reference: body.returns_reference,
        state: State::Created,
        leaf: None,
        delegator: Delegator::None,
        item: None,
        first_yield: false,
        largest_key: -1,
    }));
    object
}

pub(crate) enum Suspension {
    Yield {
        destination: Reg,
        key: Option<Value>,
        value: Value,
    },
    Delegate {
        destination: Reg,
        source: Value,
    },
}

impl Vm {
    #[cold]
    pub(crate) fn execute_generator(
        &mut self,
        instruction: Instruction,
        stop: usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        match instruction {
            Instruction::GeneratorStart => self.start_generator(stop),
            Instruction::Yield { .. } if self.force_closing_generator() => Err(NativeError::error(
                "Cannot yield from finally in a force-closed generator",
            )),
            Instruction::YieldFrom { .. } if self.force_closing_generator() => Err(
                NativeError::error("Cannot use \"yield from\" in a force-closed generator"),
            ),
            Instruction::Yield { dst, key, value } => {
                let exit = self.generator_yield(dst, key, value);
                if self.runs_looped_generator()
                    && !self.pending_callbacks
                    && !self.generator_releases_pending()
                {
                    return self.land_suspension().map(|()| None);
                }
                Ok(Some(exit))
            }
            Instruction::YieldFrom { src, .. }
                if self.is_missing_operand(src) || self.runs_looped_generator() =>
            {
                Ok(Some(BatchExit::Instruction(instruction)))
            }
            Instruction::YieldFrom { dst, src } => Ok(Some(self.generator_delegate(dst, src))),
            Instruction::GeneratorReturn { src } => {
                let Some(value) = self.read_defined_local(src) else {
                    return Ok(Some(BatchExit::Instruction(instruction)));
                };
                self.finish_generator(value, stop)
                    .map(|value| value.map(BatchExit::Returned))
            }
            _ => Err(internal_error!("generator instruction")),
        }
    }

    /// This is the first instruction after the call's argument prologue.
    #[cold]
    pub(crate) fn start_generator(
        &mut self,
        stop: usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("generator frame"))?;
        let closure = frame.closure().cloned();
        let constructed = if frame.frame.kind() == CallKind::Constructor {
            Some(
                frame
                    .this()
                    .cloned()
                    .ok_or_else(|| internal_error!("generator constructor receiver"))?,
            )
        } else {
            None
        };
        let frame = frame.frame;
        let destination = frame.destination();
        // The property operation receives the generator immediately. Its
        // continuation belongs to the caller, outside the detached activation.
        let continuation = if frame.has_extras() && destination.is_none() {
            self.call_stack.current_extras_mut().property_hook.take()
        } else {
            None
        };
        let first_generator = self.generator_releases.is_none();
        let releases = self.generator_releases()?.clone();
        let mut activation = Activation::new(frame);
        self.stacks().suspend(&mut activation)?;
        let object = create(
            &self.code,
            &mut self.classes,
            &releases,
            activation,
            closure,
        );
        // new returns its receiver even when its constructor call returns a generator.
        let value = Value::Object(constructed.unwrap_or(object));
        if self.call_stack.depth() == stop {
            return Ok(Some(BatchExit::Returned(value)));
        }
        if let Some(destination) = destination {
            self.set(destination, value);
        } else if let Some(continuation) = continuation {
            self.returned_hook = Some(crate::property_hook_continuation::ReturnedHook {
                continuation,
                value,
            });
            self.pending_callbacks = true;
            return Ok(Some(BatchExit::Handlers));
        }
        Ok(first_generator.then_some(BatchExit::GeneratorTracking))
    }

    /// What `var_dump($generator)` shows as its function.
    pub(crate) fn generator_name(&self, object: &Object) -> phera_extension_api::NativeResult {
        let function = state(object, |generator| generator.function)?;
        Ok(Value::from(self.code.function(function).name.as_str()))
    }

    #[cold]
    pub(crate) fn generator_yield(
        &mut self,
        destination: Reg,
        key: Option<Reg>,
        value: Option<Reg>,
    ) -> BatchExit {
        let by_reference = self
            .current()
            .is_some_and(|frame| frame.function().returns_reference);
        let value = value.map_or(Value::Null, |source| {
            if by_reference {
                let value = self
                    .current_slot_mut(source)
                    .and_then(|slot| slot.clone())
                    .unwrap_or_default();
                if !value.is_reference() {
                    self.diagnostic(
                        "Notice",
                        "Only variable references should be yielded by reference".into(),
                    );
                }
                value
            } else {
                self.read_local(source)
            }
        });
        let key = key.map(|source| self.read_local(source));
        self.generator_suspension = Some(Suspension::Yield {
            destination,
            key,
            value,
        });
        BatchExit::GeneratorSuspended
    }

    /// Consumed operands may be scratch registers or named locals after optimization.
    pub(crate) fn discard_generator_temporary(&mut self, register: Reg) {
        if self
            .current()
            .is_some_and(|frame| register.index() >= frame.function().locals.len())
            && let Some(slot) = self.current_slot_mut(register)
        {
            *slot = None;
        }
    }

    #[cold]
    pub(crate) fn generator_delegate(&mut self, destination: Reg, source: Reg) -> BatchExit {
        let value = self.read_local(source);
        self.discard_generator_temporary(source);
        let source = value;
        self.generator_suspension = Some(Suspension::Delegate {
            destination,
            source,
        });
        BatchExit::GeneratorSuspended
    }
}

fn state<T>(object: &Object, act: impl FnOnce(&mut Generator) -> T) -> Result<T, NativeError> {
    let mut storage = object
        .native
        .try_borrow_mut()
        .map_err(|_| internal_error!("Generator storage borrowed"))?;
    let generator = storage
        .as_mut()
        .and_then(|state| state.downcast_mut::<Generator>())
        .ok_or_else(|| internal_error!("Generator storage"))?;
    Ok(act(generator))
}

pub(crate) fn generator_object(object: &Object) -> bool {
    object.class.name() == "Generator"
}
