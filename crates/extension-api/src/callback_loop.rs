//! Built-ins that call PHP back once per item, written as a state the VM
//! steps instead of a future that awaits each callback.
//!
//! ```php
//! // One callback per match: 14 matches, 14 calls into PHP.
//! preg_replace_callback('/\d+/', fn ($m) => $m[0] * 2, $text);
//! ```
//!
//! An async built-in awaits every callback: a prepared call, a callback
//! window, a fresh run of the interpreter loop and two futures, about 2,000
//! machine instructions per call before the callback does anything. A
//! [`CallbackLoop`] is the same built-in turned inside out. It never calls
//! PHP itself: each step says what it wants next ([`LoopStep`]), and the VM
//! enters the callback as an ordinary frame on its own frame stack, in the
//! same interpreter loop, and hands the returned value to the next step.
//!
//! A built-in registers one with [`Registry::function_with_callback_loop`]
//! next to its async handler. The VM uses the loop only when every callback
//! is plain PHP code it can enter directly (a closure, a function or a
//! method, by-value parameters, not a generator) and the call itself is
//! plain; anything else runs the async handler as before. So
//! [`CallbackLoopFn`] and [`CallbackLoop::callbacks`] must not change
//! anything a PHP program can observe: the VM may still decide on the async
//! handler after them.
//!
//! A loop can also ask for methods of objects it meets on the way
//! ([`LoopStep::CallMethod`], `json_encode` of a `JsonSerializable`). It may
//! have no callbacks at all.
//!
//! [`Registry::function_with_callback_loop`]: crate::Registry::function_with_callback_loop

use phera_value::{Object, Shared, Value};

use crate::{Context, NativeResult, PropertyViewRequest};

/// Reads a call's arguments and, when the loop can take the call, returns
/// the loop, not yet started. `None` leaves the call to the async handler.
/// Called before the VM has decided, so it must have no side effects.
pub type CallbackLoopFn = fn(&[Value]) -> Option<Box<dyn CallbackLoop>>;

/// What a callback loop wants next.
pub enum LoopStep {
    /// Call callback number `callback` (an index into
    /// [`CallbackLoop::callbacks`]) with `argument`, then
    /// [`CallbackLoop::resume`] with what it returns.
    Call { callback: usize, argument: Value },
    /// Call this public method of `object` without arguments, then
    /// [`CallbackLoop::resume`] with what it returns.
    CallMethod {
        object: Shared<Object>,
        method: &'static str,
    },
    /// Convert this value to a string the way PHP does, which may run its
    /// `__toString()`, then [`CallbackLoop::resume`] with the string as a
    /// `Value::String`. The VM asks this only for objects; a loop converts
    /// other values itself.
    Stringify(Value),
    /// The properties of an object whose hooks or initializer have to run.
    /// The loop ends here: the request's continuation does the rest of the
    /// built-in, as it does for the async handler.
    View(PropertyViewRequest),
    /// The built-in returns this.
    Done(NativeResult),
}

/// A built-in in the middle of its callbacks (see the module).
pub trait CallbackLoop {
    /// The callables the call passed, in the order [`LoopStep::Call`]
    /// numbers them. The VM resolves them all before the loop starts.
    fn callbacks(&self) -> &[Value];

    /// The first step, once the VM has taken the call.
    fn start(&mut self, context: &mut dyn Context) -> LoopStep;

    /// The next step, with what the last callback returned (or the string a
    /// [`LoopStep::Stringify`] asked for). Never [`LoopStep::Stringify`] of
    /// a string.
    fn resume(&mut self, context: &mut dyn Context, returned: Value) -> LoopStep;

    /// A callback, or a `__toString()` the loop asked for, threw. The VM
    /// throws that from the built-in's call; before it does, the loop does
    /// what PHP still does on the way out (`preg_replace_callback` goes on
    /// matching the other subjects of an array to count them, then writes
    /// `$count`). Must not warn: PHP gives no new warnings while an
    /// exception is on its way.
    fn abandon(&mut self, context: &mut dyn Context);
}
