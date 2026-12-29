//! Abandoning a suspended generator runs its pending finally bodies.
//!
//! ```php
//! function open() { try { yield; } finally { echo 'closed'; } }
//! $stream = open();
//! $stream->rewind();
//! unset($stream);
//! ```

use phera_value::Shared;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use phera_extension_api::{LocalFuture, NativeError, Unwind};
use phera_value::{Object, Value};

use crate::{
    Vm, classes::Class, diagnostics::SourceLocation, error_traces::NativeCaller,
    exception_unwind::append_previous, exceptions::Thrown, finally::Continuation,
};

use super::{
    Generator, Item, State,
    activation::{Activation, Window},
    delegation::Delegate,
};

pub(crate) struct Releases {
    /// `Generator`, for the generators that the interpreter loop makes.
    pub(super) class: Rc<Class>,
    pending: Cell<bool>,
    /// How many generators are being released inside each other.
    depth: Cell<u8>,
    queue: RefCell<Vec<Released>>,
    /// How many entries wait for the `finally` body that runs now: the
    /// generators that delegate to the one it belongs to.
    held: Cell<usize>,
    /// How many [`Held`] there are.
    holds: Cell<u8>,
}

/// Holds back what was released before a `finally` body or a destructor until
/// it has run.
struct Held<'a> {
    releases: &'a Releases,
    before: usize,
}

impl Drop for Held<'_> {
    fn drop(&mut self) {
        let releases = self.releases;
        // Bodies in different fibers can end in any order.
        releases.held.set(self.before.min(releases.held.get()));
        releases.holds.set(releases.holds.get().saturating_sub(1));
        releases.pending.set(releases.len() > releases.held.get());
    }
}

impl Releases {
    fn new(class: Rc<Class>) -> Self {
        Self {
            class,
            pending: Cell::new(false),
            depth: Cell::new(0),
            queue: RefCell::default(),
            held: Cell::new(0),
            holds: Cell::new(0),
        }
    }

    /// The same for a fork, which has released nothing yet.
    pub(crate) fn fresh(&self) -> Self {
        Self::new(self.class.clone())
    }

    #[inline]
    fn push(&self, item: Released) {
        self.queue.borrow_mut().push(item);
        self.pending.set(true);
    }

    #[inline]
    fn pop(&self) -> Option<Released> {
        let mut queue = self.queue.borrow_mut();
        let item = if queue.len() > self.held.get() {
            queue.pop()
        } else {
            None
        };
        if queue.len() <= self.held.get() {
            self.pending.set(false);
        }
        item
    }

    fn len(&self) -> usize {
        self.queue.borrow().len()
    }

    /// Holds back the first `count` entries.
    fn hold(&self, count: usize) -> Held<'_> {
        let before = self.held.replace(count);
        self.holds.set(self.holds.get().saturating_add(1));
        self.pending.set(self.len() > count);
        Held {
            releases: self,
            before,
        }
    }
}

/// A chain of generators and objects that hold each other is released on the
/// stack up to this depth, and through the queue below it.
const NESTED_RELEASES: u8 = 32;

pub(crate) type ReleaseQueue = Weak<Releases>;

enum Released {
    Owners {
        activation: Activation,
        state: State,
        item: Option<Item>,
        closure: Option<Shared<Object>>,
    },
    /// Its `finally` blocks run, and then what it yielded is released.
    Close {
        activation: Activation,
        item: Option<Item>,
        closure: Option<Shared<Object>>,
    },
}

struct ClosingComplete;

/// FINALLY_RETURN ends the forced close subroutine without executing its normal successor.
pub(crate) fn close_complete() -> NativeError {
    NativeError::Unwind(Unwind(Box::new(ClosingComplete)))
}

impl Generator {
    /// Whether it has ended, and left nothing that has an order of release.
    #[inline]
    fn owns_nothing(&self) -> bool {
        let plain = |value: &Value| {
            matches!(
                value,
                Value::Null
                    | Value::Boolean(_)
                    | Value::Int(_)
                    | Value::Double(_)
                    | Value::InternedStr(_)
                    | Value::String(_)
            )
        };
        let ended = match &self.state {
            State::Returned(value) => plain(value),
            State::Failed => true,
            _ => false,
        };
        ended
            && self
                .closure
                .as_ref()
                .is_none_or(|closure| Shared::strong_count(closure) > 1)
            && self
                .item
                .as_ref()
                .is_none_or(|item| plain(&item.key) && plain(&item.value))
    }
}

impl Drop for Generator {
    fn drop(&mut self) {
        let pool = self.pool.upgrade();
        if self.has_finally
            && let Some(pool) = &pool
        {
            pool.no_longer_expect_close();
        }
        if self.owns_nothing() {
            return;
        }
        let Some(queue) = self.releases.upgrade() else {
            return;
        };
        let state = std::mem::replace(&mut self.state, State::Failed);
        let activation = self.activation.take();
        let (item, closure) = (self.item.take(), self.closure.take());
        let depth = queue.depth.get();
        // Without a `finally` block there is no PHP code to run, so the
        // variables go now, as when a function returns.
        if let Some(pool) = &pool
            && !self.has_finally
            && depth < NESTED_RELEASES
        {
            queue.depth.set(depth + 1);
            pool.release_later(state.into_values((activation, self.window), item, closure));
            queue.depth.set(depth);
            return;
        }
        queue.push(Released::Owners {
            activation,
            state,
            item,
            closure,
        });
        if let Some(pool) = pool {
            pool.close_generator();
        }
    }
}

impl State {
    /// What a generator holds, the first one to release last: a generator it
    /// delegates to, its variables, its closure, what it yielded, and what it
    /// returned.
    fn into_values(
        self,
        (activation, window): (Activation, Window),
        item: Option<Item>,
        closure: Option<Shared<Object>>,
    ) -> Vec<Value> {
        let mut values = Vec::new();
        if let Some(Item { key, value }) = item {
            values.extend([key, value]);
        }
        values.extend(closure.map(Value::Object));
        match self {
            State::Created | State::Ready | State::Yielded(_) => {
                values.extend(activation.into_values(window));
            }
            State::Delegating(_, delegate) => {
                values.extend(activation.into_values(window));
                match delegate {
                    Delegate::Array { values: array, .. } => values.push(Value::Array(array)),
                    Delegate::Generator(generator) => values.push(Value::Object(generator)),
                    Delegate::Cursor { cursor, .. } => drop(cursor),
                }
            }
            State::Returned(value) => values.insert(0, value),
            State::Running | State::Failed => {}
        }
        values
    }
}

impl Vm {
    /// The releases of the request, made for its first generator.
    pub(super) fn generator_releases(&mut self) -> Result<&Rc<Releases>, NativeError> {
        if self.generator_releases.is_none() {
            let class = self
                .classes
                .get("Generator")
                .ok_or_else(|| internal_error!("Generator class"))?;
            self.generator_releases = Some(Rc::new(Releases::new(class)));
        }
        self.generator_releases
            .as_ref()
            .ok_or_else(|| internal_error!("generator releases"))
    }

    #[inline(always)]
    pub(crate) fn generator_releases_pending(&self) -> bool {
        !self.draining_generators
            && self
                .generator_releases
                .as_ref()
                .is_some_and(|queue| queue.pending.get())
    }

    /// A generator still alive in the last destructor phase of the request:
    /// PHP destroys it there, which runs its pending `finally` blocks, as a
    /// release would. Afterwards it counts as finished.
    ///
    /// ```php
    /// function gen() { try { yield; } finally { echo "closed\n"; } }
    /// $keep = new Holder(gen());   // still alive when the script ends
    /// ```
    pub(crate) async fn close_live_generator(
        &mut self,
        object: &Object,
    ) -> Result<(), NativeError> {
        // A generator that is running, itself or at the end of its
        // `yield from` chain (on the stack of a suspended fiber), is left
        // alone: destroying the fiber unwinds it, inner frames first.
        if chain_is_running(object) {
            return Ok(());
        }
        let Ok(released) = super::state(object, |generator| Released::Owners {
            activation: generator.activation.take(),
            state: std::mem::replace(&mut generator.state, State::Returned(Value::Null)),
            item: generator.item.take(),
            closure: generator.closure.take(),
        }) else {
            return Ok(());
        };
        let Some(queue) = self.generator_releases.clone() else {
            return Ok(());
        };
        queue.push(released);
        self.drain_generator_releases().await
    }

    pub(crate) fn force_closing_generator(&self) -> bool {
        self.closing_generator == Some(self.call_stack.depth())
    }

    /// The queue keeps destruction iterative, including a chain of abandoned delegates.
    #[cold]
    pub(crate) fn drain_generator_releases(&mut self) -> LocalFuture<'_, Result<(), NativeError>> {
        self.drain_generator_releases_at(None, false)
    }

    /// The same between destructors: those of what a generator let go of run
    /// before the generator that delegated to it closes.
    pub(crate) fn close_released_generator(&mut self) -> LocalFuture<'_, Result<(), NativeError>> {
        self.drain_generator_releases_at(None, true)
    }

    fn drain_generator_releases_at(
        &mut self,
        caller: Option<SourceLocation>,
        destruct: bool,
    ) -> LocalFuture<'_, Result<(), NativeError>> {
        Box::pin(async move {
            let Some(releases) = self.generator_releases.clone() else {
                return Ok(());
            };
            let draining = std::mem::replace(&mut self.draining_generators, true);
            let result = self
                .run_generator_releases(&releases, caller.as_ref(), destruct)
                .await;
            self.draining_generators = draining;
            result
        })
    }

    /// Preserve the active exception unless releasing a frame raises a replacement.
    #[cold]
    pub(crate) fn unwind_generator_releases(
        &mut self,
        error: NativeError,
    ) -> LocalFuture<'_, NativeError> {
        Box::pin(async move {
            let previous = self.materialize_error(error);
            if matches!(&previous, NativeError::Unwind(error)
                if error.0.is::<crate::last_error::FatalDiagnostic>())
            {
                return previous;
            }
            let caller = match &previous {
                NativeError::Unwind(error) if self.current().is_none() => {
                    error.0.downcast_ref::<Thrown>().map(Thrown::location)
                }
                _ => None,
            };
            match self.drain_generator_releases_at(caller, false).await {
                Ok(()) => previous,
                Err(error) => {
                    let replacement = self.materialize_error(error);
                    if let (NativeError::Unwind(current), NativeError::Unwind(old)) =
                        (&replacement, previous)
                        && let (Some(current), Ok(old)) = (
                            current.0.downcast_ref::<Thrown>(),
                            old.0.downcast::<Thrown>(),
                        )
                    {
                        append_previous(&current.object, 1, old.object);
                    }
                    replacement
                }
            }
        })
    }

    async fn run_generator_releases(
        &mut self,
        queue: &Releases,
        caller: Option<&SourceLocation>,
        destruct: bool,
    ) -> Result<(), NativeError> {
        while let Some(released) = queue.pop() {
            // What this generator lets go of comes before these.
            let mut waiting = queue.len();
            match released {
                Released::Owners {
                    activation,
                    state,
                    item,
                    closure,
                } => {
                    let close = Released::Close {
                        activation,
                        item,
                        closure,
                    };
                    match state {
                        State::Yielded(_) | State::Ready => queue.push(close),
                        State::Delegating(_, delegate) => {
                            queue.push(close);
                            waiting += 1;
                            drop(delegate);
                        }
                        _ => drop((close, state)),
                    }
                }
                Released::Close {
                    activation,
                    mut item,
                    mut closure,
                } => {
                    let held = queue.hold(waiting);
                    let closed = self
                        .close_generator(activation, (&mut item, &mut closure), caller)
                        .await;
                    drop(held);
                    drop(closure);
                    if let Some(Item { key, value }) = item {
                        drop(value);
                        drop(key);
                    }
                    closed?;
                }
            }
            // This is a call inside the last one, so a long chain of objects
            // that hold generators leaves the rest to its first call.
            if destruct && queue.holds.get() < NESTED_RELEASES && self.destructors_due() {
                let held = queue.hold(waiting);
                let destructed = self.run_destructors().await;
                drop(held);
                destructed?;
            }
        }
        Ok(())
    }

    /// Runs the `finally` blocks that the generator waits in, and releases
    /// its frame. Without one, `item` and `closure` go along in PHP's order.
    async fn close_generator(
        &mut self,
        mut activation: Activation,
        (item, closure): (&mut Option<Item>, &mut Option<Shared<Object>>),
        caller: Option<&SourceLocation>,
    ) -> Result<(), NativeError> {
        if self.fiber_bailout {
            return Ok(());
        }
        let position = activation.frame.ip().saturating_sub(1);
        let handlers: Vec<_> = self
            .code
            .function(activation.frame.function)
            .handlers
            .iter()
            .filter(|handler| handler.start.index() <= position && position < handler.end.index())
            .filter_map(|handler| handler.finally.map(|target| (handler.exception, target)))
            .collect();
        if handlers.is_empty() {
            let window = Window::of(self.code.function(activation.frame.function));
            self.object_ids.release_later(State::Ready.into_values(
                (activation, window),
                item.take(),
                closure.take(),
            ));
            return Ok(());
        }
        let stop = self.call_stack.depth();
        let caller_silence = self.diagnostic_reporter.silence();
        let previous = self.closing_generator.replace(stop + 1);
        if let Some(caller) = caller {
            self.push_native_callback(NativeCaller::Internal(Some(caller.clone())));
        }
        self.restore_generator_frame(&mut activation);
        // The suspended expression's unfinished arguments cannot enter the cleanup.
        if let Some(frame) = self.current() {
            let end = frame.end();
            self.call_stack.abandon_calls_from(end);
            self.registers.truncate(end);
        }
        let result = self.run_closing_finally(handlers, stop).await;
        if caller.is_some() {
            self.native_callback_sites.pop();
        }
        self.closing_generator = previous;
        self.restore_silence(caller_silence);
        if self.call_stack.depth() > stop {
            self.finish_return_value(Value::Null, stop)?;
        }
        result
    }

    async fn run_closing_finally(
        &mut self,
        handlers: Vec<(phera_bytecode::Reg, phera_bytecode::Target)>,
        stop: usize,
    ) -> Result<(), NativeError> {
        for (state, target) in handlers {
            self.enter_finally(state, target, Continuation::GeneratorClose)?;
            match self.interpret(stop).await {
                Err(NativeError::Unwind(ref payload)) if payload.0.is::<ClosingComplete>() => {}
                Err(error) => return Err(error),
                Ok(_) => return Ok(()),
            }
        }
        Ok(())
    }
}

/// Whether the generator, or the generator its `yield from` chain ends in,
/// is running. The chain is followed in a loop, one delegate at a time.
fn chain_is_running(object: &Object) -> bool {
    let mut current: Option<Shared<Object>> = None;
    loop {
        let link = super::state(
            current.as_deref().unwrap_or(object),
            |generator| match &generator.state {
                State::Running => Err(true),
                State::Delegating(_, super::delegation::Delegate::Generator(delegate)) => {
                    Ok(delegate.clone())
                }
                _ => Err(false),
            },
        );
        match link {
            Ok(Ok(delegate)) => current = Some(delegate),
            Ok(Err(running)) => return running,
            Err(_) => return false,
        }
    }
}
