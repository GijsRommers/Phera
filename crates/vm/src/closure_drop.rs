//! Captured closure chains are freed iteratively: `$next = fn() => $previous;` may be very deep.

use std::rc::Rc;

use phera_value::Value;

use crate::calls::call_state::CallTarget;
use crate::closures::ClosureState;

impl Drop for ClosureState {
    /// Native payloads are opaque to the value crate's iterative array/object drop.
    fn drop(&mut self) {
        let mut pending = Vec::new();
        drain_state(self, &mut pending);
        while let Some(value) = pending.pop() {
            match value {
                Value::Reference(reference) => {
                    if let Ok(reference) = Rc::try_unwrap(reference) {
                        pending.push(reference.into_inner());
                    }
                }
                Value::Array(array) if Rc::strong_count(&array) == 1 => {
                    push_last_first(&mut pending, array.values().cloned());
                    // Pending owners prevent the array's own drop from freeing native payloads.
                }
                // An object with a due destructor is handed to the
                // interpreter whole when it drops (see `crate::destructors`).
                Value::Object(object)
                    if Rc::strong_count(&object) == 1
                        && object.destruction() != phera_value::Destruction::Due =>
                {
                    // The object goes below what it holds, whose ids come
                    // free first (see `PhpArray::release_object`).
                    let shell = pending.len();
                    pending.push(Value::Object(object.clone()));
                    let native = object.native.borrow_mut().take();
                    if let Some(native) = native
                        && let Ok(mut state) = native.downcast::<ClosureState>()
                    {
                        drain_state(&mut state, &mut pending);
                    }
                    let properties = object.to_array();
                    push_last_first(&mut pending, properties.values().cloned());
                    object.update(|properties| *properties = Default::default());
                    if pending.len() == shell + 1 {
                        pending.pop();
                    }
                }
                _ => {}
            }
        }
    }
}

/// The list is freed from its end, and PHP frees these in order.
fn push_last_first(pending: &mut Vec<Value>, values: impl Iterator<Item = Value>) {
    let start = pending.len();
    pending.extend(values);
    pending[start..].reverse();
}

/// Empty a state before dropping it so the next payload's Drop has constant depth.
///
/// PHP frees the captured variables in order, then the static ones, then
/// `$this`, so they go into the list the other way round.
fn drain_state(state: &mut ClosureState, pending: &mut Vec<Value>) {
    if let Some(callee) = Rc::get_mut(&mut state.callee)
        && let CallTarget::Method { context, .. } = &mut callee.target
        && let Some(receiver) = context.receiver.take()
        && Rc::strong_count(&receiver) == 1
    {
        pending.push(Value::Object(receiver));
    }
    if let Some(context) = &mut state.context
        && let Some(receiver) = context.receiver.take()
        && Rc::strong_count(&receiver) == 1
    {
        pending.push(Value::Object(receiver));
    }
    if let Some(statics) = &state.statics
        && Rc::strong_count(statics) == 1
    {
        pending.extend(statics.borrow_mut().drain().map(|(_, value)| value));
    }
    let captures = state.captures.drain(..).flatten().filter(|value| {
        matches!(
            value,
            Value::Reference(_) | Value::Object(_) | Value::Array(_) | Value::Resource(_)
        )
    });
    push_last_first(pending, captures);
}
