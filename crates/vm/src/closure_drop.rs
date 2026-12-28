//! Freeing what a closure holds, in PHP's order.
//!
//! ```php
//! $handler = function () use ($logger) { $this->handle($logger); };
//! $handler = null;                       // frees $logger, then $this
//! $next = fn () => $previous;            // chains of these can be very deep
//! ```
//!
//! The value crate frees arrays and objects without recursion, but does not
//! see what a closure holds: that is freed by the closure's own drop. So a
//! closure in a closure takes some stack, and one that is nested deeper than
//! [`MAX_NESTED`] is freed by a walk that looks into closures as well.

use phera_value::Shared;
use std::cell::Cell;
use std::rc::Rc;

use phera_value::{Object, Value, release_values};

use crate::calls::call_state::CallTarget;
use crate::closures::ClosureState;

/// How many closures, each freed by the one around it, use the stack.
const MAX_NESTED: u32 = 32;

thread_local! {
    /// How many closures are being freed.
    static NESTED: Cell<u32> = const { Cell::new(0) };
}

/// Counts one closure for as long as what it holds is being freed.
struct Nested;

impl Nested {
    fn enter() -> Option<Self> {
        NESTED.with(|nested| {
            let outer = nested.get();
            (outer < MAX_NESTED).then(|| {
                nested.set(outer + 1);
                Self
            })
        })
    }
}

impl Drop for Nested {
    fn drop(&mut self) {
        NESTED.with(|nested| nested.set(nested.get() - 1));
    }
}

impl Drop for ClosureState {
    fn drop(&mut self) {
        if !self.keeps_all_it_holds() {
            self.release();
        }
    }
}

impl ClosureState {
    /// Whether everything this closure holds has other owners: then its
    /// release only counts handles down.
    fn keeps_all_it_holds(&self) -> bool {
        let receiver = self
            .context
            .as_ref()
            .and_then(|context| context.receiver.as_ref());
        // Each of them may be the same value: `function () use ($a, $b)`
        // where `$a` and `$b` are one object.
        let handles = self.captures.len() + usize::from(receiver.is_some());
        !matches!(
            self.target(),
            Some(CallTarget::Method { .. } | CallTarget::Magic(_) | CallTarget::Closure(_))
        ) && self
            .statics
            .as_ref()
            .is_none_or(|statics| Rc::strong_count(statics) > 1)
            && receiver.is_none_or(|receiver| Shared::strong_count(receiver) > handles)
            && self.captures.iter().flatten().all(|value| match value {
                Value::Reference(shared) => Shared::strong_count(shared) > handles,
                Value::Object(shared) => Shared::strong_count(shared) > handles,
                Value::Array(shared) => Shared::strong_count(shared) > handles,
                value => !is_owner(value),
            })
    }

    #[inline(never)]
    fn release(&mut self) {
        if self.release_at_once() {
            return;
        }
        let mut pending = Vec::new();
        drain_state(self, &mut pending);
        if pending.is_empty() {
            return;
        }
        match Nested::enter() {
            Some(_nested) => release_values(pending),
            None => release_deep(pending),
        }
    }
}

impl ClosureState {
    /// Frees the captured variables and then `$this`, as long as each of them
    /// goes without a list of what it held in its turn.
    ///
    /// ```php
    /// fn ($request) => $pipe($request, $next);   // $next is a closure
    /// ```
    ///
    /// `false` when something is left for the list; what is gone was before
    /// it in PHP's order.
    fn release_at_once(&mut self) -> bool {
        if self.described.is_some() || self.statics.is_some() {
            return false;
        }
        let Some(_nested) = Nested::enter() else {
            return false;
        };
        for slot in &mut self.captures {
            if slot.as_ref().is_some_and(|value| !goes_at_once(value)) {
                return false;
            }
            drop(slot.take());
        }
        let context = self.context.as_mut();
        if let Some(receiver) = context.and_then(|context| context.receiver.take()) {
            if object_goes_at_once(&receiver) {
                drop(receiver);
            } else {
                // Also with another owner: that one can go in a destructor
                // that a captured variable left waiting.
                release_values(vec![Value::Object(receiver)]);
            }
        }
        true
    }
}

/// Whether dropping the value frees nothing else, or only what a closure
/// holds, which the closure's own drop frees in order.
#[inline]
fn goes_at_once(value: &Value) -> bool {
    match value {
        Value::Object(object) => object_goes_at_once(object),
        Value::Array(array) => Shared::strong_count(array) > 1,
        Value::Reference(reference) => Shared::strong_count(reference) > 1,
        value => !is_owner(value),
    }
}

/// The same for an object. One behind releases that wait for the interpreter
/// waits too.
#[inline]
fn object_goes_at_once(object: &Shared<Object>) -> bool {
    !object.waits_for_releases()
        && (Shared::strong_count(object) > 1
            // A closure has no properties and no destructor.
            || object
                .native
                .try_borrow()
                .is_ok_and(|native| native.as_ref().is_some_and(|state| state.is::<ClosureState>())))
}

/// Frees the values, the last one first, and what they are the last owners
/// of, without recursion for any of it.
#[cold]
#[inline(never)]
fn release_deep(mut pending: Vec<Value>) {
    while let Some(value) = pending.pop() {
        match value {
            Value::Reference(reference) => {
                if let Ok(reference) = Shared::try_unwrap(reference) {
                    pending.push(reference.into_inner());
                }
            }
            Value::Array(array) if Shared::strong_count(&array) == 1 => {
                push_last_first(&mut pending, array.values().cloned());
                // Pending owners prevent the array's own drop from freeing native payloads.
            }
            // The interpreter is to run a destructor first.
            Value::Object(object) if object.waits_for_releases() => {
                let pool = object.pool();
                pending.push(Value::Object(object));
                if let Some(pool) = pool {
                    pool.release_later(pending);
                }
                return;
            }
            // An object with a due destructor is handed to the
            // interpreter whole when it drops (see `crate::destructors`).
            Value::Object(object)
                if Shared::strong_count(&object) == 1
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
    // A captured value can be the last other owner of `$this`. Without one,
    // an object that has other owners needs no place in the list.
    let (captures, statics) = (&state.captures, &state.statics);
    let waits = |receiver: &Shared<Object>| {
        Shared::strong_count(receiver) == 1
            || captures.iter().flatten().any(is_owner)
            || statics
                .as_ref()
                .is_some_and(|statics| Rc::strong_count(statics) == 1)
    };
    if let Some(callee) = &mut state.described
        && let Some(callee) = Rc::get_mut(callee)
        && let CallTarget::Method { context, .. } = &mut callee.target
        && let Some(receiver) = context.receiver.take()
        && waits(&receiver)
    {
        pending.push(Value::Object(receiver));
    }
    if let Some(context) = &mut state.context
        && let Some(receiver) = context.receiver.take()
        && waits(&receiver)
    {
        pending.push(Value::Object(receiver));
    }
    if let Some(statics) = &state.statics
        && Rc::strong_count(statics) == 1
    {
        pending.extend(statics.borrow_mut().drain().map(|(_, value)| value));
    }
    push_last_first(pending, state.captures.drain(..).flatten().filter(is_owner));
}

/// Whether other values can go with this one.
fn is_owner(value: &Value) -> bool {
    matches!(
        value,
        Value::Reference(_) | Value::Object(_) | Value::Array(_) | Value::Resource(_)
    )
}
