//! A driver walks generator delegates on the heap and routes sends and exceptions.
//!
//! ```php
//! function outer($inner) { return yield from $inner; }
//! $outer = outer($inner);
//! $outer->send('reply'); // reaches the innermost suspended yield
//! ```

use phera_value::Shared;
use std::collections::HashSet;

use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::{Vm, calls::execution_loop::YIELD_AFTER_STEPS, inline_stack::InlineStack};

use super::{Generator, Item, State, state};
use super::{
    delegation::Delegate,
    execution::{Input, Progress},
};

pub(super) enum Motion {
    Observe,
    Advance(Input),
}

enum Position {
    Local,
    Delegates(Shared<Object>),
    Returned(Value),
    Failed,
}

pub(super) type Ancestors = InlineStack<Shared<Object>>;

struct Drive {
    ancestors: Ancestors,
    seen: Option<HashSet<*const Object>>,
}

impl Drive {
    fn contains(&self, object: &Shared<Object>) -> bool {
        match &self.seen {
            Some(seen) => seen.contains(&Shared::as_ptr(object)),
            None => self
                .ancestors
                .iter()
                .any(|parent| Shared::ptr_eq(parent, object)),
        }
    }

    fn push(&mut self, parent: Shared<Object>) {
        let address = Shared::as_ptr(&parent);
        self.ancestors.push(parent);
        if let Some(seen) = &mut self.seen {
            seen.insert(address);
        } else if self.ancestors.len() > 8 {
            self.seen = Some(self.ancestors.iter().map(Shared::as_ptr).collect());
        }
    }

    fn pop(&mut self) -> Option<Shared<Object>> {
        let parent = self.ancestors.pop()?;
        if let Some(seen) = &mut self.seen {
            seen.remove(&Shared::as_ptr(&parent));
        }
        Some(parent)
    }
}

impl Vm {
    pub(super) async fn advance_generator(
        &mut self,
        object: Shared<Object>,
        input: Input,
    ) -> Result<Shared<Object>, NativeError> {
        let open = state(&object, |generator| {
            let open = is_open(generator);
            if open {
                generator.first_yield = false;
            }
            open
        })?;
        if !open {
            if let Input::Throw(error) = input {
                return Err(error);
            }
            return Ok(object);
        }
        self.drive_generator(object, Motion::Advance(input)).await
    }

    pub(super) async fn drive_generator(
        &mut self,
        mut object: Shared<Object>,
        mut motion: Motion,
    ) -> Result<Shared<Object>, NativeError> {
        let mut drive = Drive {
            ancestors: Ancestors::new(),
            seen: None,
        };
        loop {
            let position = state(&object, |generator| match &generator.state {
                State::Delegating(_, Delegate::Generator(delegate)) => {
                    Position::Delegates(delegate.clone())
                }
                State::Returned(value) => Position::Returned(value.clone()),
                State::Failed => Position::Failed,
                _ => Position::Local,
            })?;
            let input = match position {
                Position::Delegates(delegate) => {
                    if drive.ancestors.len() >= self.frame_limit {
                        let error = NativeError::error(format!(
                            "Maximum call stack depth of {} exceeded",
                            self.frame_limit,
                        ));
                        leave_delegate(&object, Input::Throw(error))?
                    } else if drive.contains(&delegate) {
                        let input = Input::Throw(impossible_delegation());
                        leave_delegate(&object, input)?
                    } else {
                        drive.push(object);
                        if drive.ancestors.len().is_multiple_of(YIELD_AFTER_STEPS) {
                            tokio::task::yield_now().await;
                        }
                        object = delegate;
                        continue;
                    }
                }
                Position::Returned(value) => {
                    let Some(parent) = drive.pop() else {
                        return Ok(object);
                    };
                    if matches!(motion, Motion::Observe) {
                        retain_delegate_value(&parent, &object, value)?;
                        return Ok(parent);
                    }
                    state(&parent, |parent| parent.keep_last_element_of(&object))?;
                    object = parent;
                    leave_delegate(&object, Input::Complete(value))?
                }
                Position::Failed => {
                    let Some(parent) = drive.pop() else {
                        return Ok(object);
                    };
                    object = parent;
                    leave_delegate(
                        &object,
                        Input::Throw(NativeError::throw(
                            "ClosedGeneratorException",
                            "Generator yielded from aborted, no return value available",
                        )),
                    )?
                }
                Position::Local => {
                    if matches!(&motion, Motion::Observe) && !state(&object, needs_priming)? {
                        drive.remember_leaf(&object)?;
                        return Ok(object);
                    }
                    let input = match std::mem::replace(&mut motion, Motion::Observe) {
                        Motion::Observe => Input::Begin,
                        Motion::Advance(input) => input,
                    };
                    match claim(&object, input)? {
                        Some(claimed) => claimed,
                        None => return Ok(object),
                    }
                }
            };

            let mut outcome = self
                .run_generator_frame(&object, input, &mut drive.ancestors)
                .await;
            let progress = loop {
                match outcome {
                    Ok(progress) => break progress,
                    Err(error) => {
                        let Some(parent) = drive.pop() else {
                            return Err(error);
                        };
                        object = parent;
                        let input = leave_delegate(&object, Input::Throw(error))?;
                        outcome = self
                            .run_generator_frame(&object, input, &mut drive.ancestors)
                            .await;
                    }
                }
            };
            motion = match progress {
                Progress::Visible => {
                    drive.remember_leaf(&object)?;
                    return Ok(object);
                }
                Progress::Complete if drive.ancestors.is_empty() => return Ok(object),
                Progress::Complete => Motion::Advance(Input::Begin),
                Progress::Delegated => Motion::Observe,
            };
        }
    }
}

impl Drive {
    fn remember_leaf(&self, leaf: &Shared<Object>) -> Result<(), NativeError> {
        let Some(root) = self.ancestors.iter().next() else {
            return Ok(());
        };
        let local = state(leaf, |generator| {
            matches!(generator.state, State::Yielded(..))
        })?;
        state(root, |generator| {
            generator.leaf = local.then(|| Shared::downgrade(leaf));
        })
    }
}

/// Marks the generator as running and answers what its frame, which the
/// caller must put on the stack, goes on with. `None` when it has ended.
fn claim(object: &Object, input: Input) -> Result<Option<Input>, NativeError> {
    state(object, |generator| {
        let previous = std::mem::replace(&mut generator.state, State::Running);
        match previous {
            State::Created => Ok(Some(Input::Begin)),
            State::Ready => Ok(Some(input)),
            State::Yielded(destination) => Ok(Some(input.at_yield(destination))),
            State::Delegating(destination, delegate) => {
                let input = match input {
                    Input::Throw(_) => input,
                    Input::Complete(value) => Input::Receive(destination, value),
                    _ => Input::Poll(destination, delegate),
                };
                Ok(Some(input))
            }
            other => {
                let running = matches!(other, State::Running);
                generator.state = other;
                if running {
                    Err(NativeError::error(
                        "Cannot resume an already running generator",
                    ))
                } else {
                    Ok(None)
                }
            }
        }
    })?
}

fn leave_delegate(object: &Object, input: Input) -> Result<Input, NativeError> {
    claim(object, input)?.ok_or_else(|| internal_error!("return to a generator delegate"))
}

fn retain_delegate_value(parent: &Object, child: &Object, value: Value) -> Result<(), NativeError> {
    let last = state(child, |child| {
        child.item.as_ref().map(|item| item.value.clone())
    })?;
    state(parent, |parent| {
        let previous = std::mem::replace(&mut parent.state, State::Failed);
        let State::Delegating(destination, _) = previous else {
            parent.state = previous;
            return Err(internal_error!("closed generator delegate"));
        };
        parent.activation.set_result(destination, value)?;
        parent.state = State::Ready;
        if let Some(value) = last {
            let key = parent.item.take().map(|item| item.key).unwrap_or_default();
            parent.item = Some(Item { key, value });
        }
        Ok(())
    })?
}

pub(super) fn is_open(generator: &Generator) -> bool {
    !matches!(generator.state, State::Returned(_) | State::Failed)
}

pub(super) fn needs_priming(generator: &mut Generator) -> bool {
    matches!(generator.state, State::Created | State::Running) && generator.item.is_none()
}

pub(super) fn impossible_delegation() -> NativeError {
    NativeError::error("Impossible to yield from the Generator being currently run")
}
