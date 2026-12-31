//! Generators that the interpreter loop resumes itself, as it calls functions.
//!
//! ```php
//! function rows($source) { foreach ($source as $row) yield clean($row); }
//! foreach (rows($file) as $row) { ... }     // IterNext, Yield, IterNext, ...
//! ```
//!
//! A step of the `foreach` moves the frame of `rows()` onto the stacks above
//! its caller's, and the loop goes on in it. The next `yield` moves it back
//! and gives the element to the caller. What the caller wants, its
//! [`Landing`], waits in [`CallStack`] beside the frame. So neither end
//! leaves the loop, whatever the body does in between: it calls functions,
//! runs other generators, or throws.
//!
//! The driver in [`super::resume`] still does everything that has to wait for
//! something, and what native code asks for. Both leave a suspended generator
//! in the same state, so each step can go either way. These functions change
//! nothing before they decline a step with [`Step::Slow`].

use phera_value::Shared;

use phera_bytecode::{
    FunctionShape, Instruction, IterId, MethodSite, Reg, SiteArgument, Target, Visibility,
};
use phera_extension_api::{GeneratorOperation, NativeError, traversal::IteratorStep};
use phera_value::{Object, Value};

use super::activation::{Activation, Stacks};
use super::batch::{self, Consumer};
use super::delegation::{Delegate, next_array_item};
use super::execution::{Input, accept_delegate};
use super::in_place::Progress;
use super::resume::Motion;
use super::trace::Site;
use super::{Delegator, Generator, Item, State, Suspension, in_place, state};
use crate::Vm;
use crate::calls::call_stack::CallStack;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::{Frame, IteratorState, TraversalMode, Walked};
use crate::calls::prepared_call::CallKind;
use crate::classes::method_table::MethodExtra;
use crate::classes::operations::ClassOperations;
use crate::classes::{Class, MethodBody};
use crate::code_table::FunctionIndex;
use crate::unit_caches::SiteOutcome;

/// A generator whose frame the interpreter loop put on the stack.
pub(crate) struct Resumed {
    /// The depth of its frame.
    frame: usize,
    generator: Shared<Object>,
    /// The generator that was asked for the element, when it delegates to
    /// `generator` with `yield from`.
    root: Option<Shared<Object>>,
    /// How many `@` were open around the caller.
    silence: usize,
    landing: Landing,
}

/// What the frame below a resumed generator waits for.
pub(crate) enum Landing {
    /// `foreach` starts, and `IterNext` reads the element.
    Start,
    /// The next element of a `foreach` by value.
    Element {
        iterator: IterId,
        key: Option<Reg>,
        value: Reg,
        end: Target,
    },
    /// The result of a method.
    Method {
        call: MethodCall,
        /// What `send()` was given, for a trace.
        sent: Option<Value>,
        destination: Reg,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MethodCall {
    Rewind,
    Valid,
    Current,
    Key,
    Next,
    Send,
}

/// What a landing takes from an element: a value and a key.
type Element = (Value, Option<Value>);

impl MethodCall {
    /// How a site calls `method`, a native method of `Generator`. The VM
    /// prepares the ones that this does not take.
    pub(crate) fn site_outcome(method: Option<&MethodExtra>, site: &MethodSite) -> SiteOutcome {
        method
            .and_then(|extra| Self::named(&extra.method.name))
            .filter(|call| call.arguments() == site.arguments as usize)
            .map_or(SiteOutcome::Vm, SiteOutcome::Generator)
    }

    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "rewind" => Self::Rewind,
            "valid" => Self::Valid,
            "current" => Self::Current,
            "key" => Self::Key,
            "next" => Self::Next,
            "send" => Self::Send,
            _ => return None,
        })
    }

    fn arguments(self) -> usize {
        usize::from(self == Self::Send)
    }

    fn operation(self, sent: Option<&Value>) -> GeneratorOperation {
        GeneratorOperation::Method(match self {
            Self::Send => {
                return GeneratorOperation::Send(sent.cloned().unwrap_or_default());
            }
            Self::Rewind => IteratorStep::Rewind,
            Self::Valid => IteratorStep::Valid,
            Self::Current => IteratorStep::Current,
            Self::Key => IteratorStep::Key,
            Self::Next => IteratorStep::Advance,
        })
    }
}

impl Landing {
    fn element(&self, item: &Item) -> Element {
        match self {
            Self::Start => (Value::Null, None),
            Self::Element { key, .. } => (
                item.value.deref().clone(),
                key.map(|_| item.key.deref().clone()),
            ),
            Self::Method { call, .. } => {
                let result = match call {
                    MethodCall::Send | MethodCall::Current => item.value.deref().clone(),
                    MethodCall::Key => item.key.clone(),
                    MethodCall::Valid => Value::Bool(true),
                    MethodCall::Next | MethodCall::Rewind => Value::Null,
                };
                (result, None)
            }
        }
    }
}

impl Stacks<'_> {
    #[inline]
    fn is_reference(&self, index: usize) -> bool {
        matches!(
            self.registers.stored_at(index),
            Some(Some(Value::Reference(_)))
        )
    }

    /// Gives the frame on top the element it waits for, or tells it that the
    /// generator has ended. Answers the instruction it goes on with.
    #[inline]
    fn land(&mut self, landing: Landing, element: Option<Element>) -> usize {
        let Some(caller) = self.calls.current().copied() else {
            return 0;
        };
        let base = caller.base();
        match landing {
            Landing::Start => caller.ip(),
            Landing::Element {
                iterator,
                key,
                value: destination,
                end,
            } => match element {
                Some((value, index)) => {
                    // The generator made a variable of the loop a reference,
                    // with `global $value`. The general `IterNext` assigns
                    // to it: the loop runs that, on the same element.
                    if self.is_reference(base + destination.index())
                        || key.is_some_and(|key| self.is_reference(base + key.index()))
                    {
                        if let Some(running) = self
                            .calls
                            .current_iterators_present()
                            .and_then(|loops| loops.get_mut(iterator.0))
                        {
                            running.next = 0;
                        }
                        return caller.ip() - 1;
                    }
                    self.registers.put(base + destination.index(), value);
                    if let Some((key, index)) = key.zip(index) {
                        self.registers.put(base + key.index(), index);
                    }
                    caller.ip()
                }
                None => {
                    if let Some(loops) = self.calls.current_iterators_present() {
                        drop(loops.remove(&iterator.0));
                    }
                    end.index()
                }
            },
            Landing::Method {
                call, destination, ..
            } => {
                let result = match element {
                    Some((result, _)) => result,
                    None if call == MethodCall::Valid => Value::Bool(false),
                    None => Value::Null,
                };
                self.registers.put(base + destination.index(), result);
                caller.ip()
            }
        }
    }
}

impl CallStack {
    /// Whether the innermost frame is a generator's that the loop resumed.
    #[inline]
    pub(crate) fn runs_looped(&self) -> bool {
        self.resumed
            .last()
            .is_some_and(|resumed| resumed.frame + 1 == self.depth())
    }

    /// Takes the record of the innermost frame off, if it is a generator's
    /// that the loop resumed.
    #[inline]
    fn end_looped(&mut self) -> Option<Resumed> {
        if self.runs_looped() {
            self.resumed.pop()
        } else {
            None
        }
    }

    /// The depth of the frame of `generator`, when the loop resumed it.
    pub(super) fn looped_frame(&self, generator: &Object) -> Option<usize> {
        self.resumed
            .iter()
            .rev()
            .find(|resumed| std::ptr::eq(Shared::as_ptr(&resumed.generator), generator))
            .map(|resumed| resumed.frame)
    }

    /// Whether a trace shows more than the frame for some looped generator:
    /// the method that resumed it, or the generators that delegate to it.
    pub(crate) fn has_looped_sites(&self) -> bool {
        self.resumed.iter().any(Resumed::shows_site)
    }

    /// Whether the frame at `depth` is a generator that the loop resumed.
    pub(crate) fn resumed_at(&self, depth: usize) -> bool {
        self.resumed
            .binary_search_by_key(&depth, |resumed| resumed.frame)
            .is_ok()
    }

    /// What a trace shows for the looped generator at `depth` beside its frame.
    pub(crate) fn looped_site(&self, depth: usize) -> Option<Site> {
        let index = self
            .resumed
            .binary_search_by_key(&depth, |resumed| resumed.frame)
            .ok()?;
        let resumed = &self.resumed[index];
        resumed.shows_site().then(|| resumed.site())
    }

    /// The script ended while generators ran: their frames are gone, and
    /// they count as finished.
    pub(crate) fn forget_looped(&mut self) {
        for resumed in std::mem::take(&mut self.resumed) {
            let _ = state(&resumed.generator, |generator| {
                generator.state = State::Failed;
            });
        }
    }
}

impl Resumed {
    fn shows_site(&self) -> bool {
        self.root.is_some() || matches!(self.landing, Landing::Method { .. })
    }

    fn asked(&self) -> &Shared<Object> {
        self.root.as_ref().unwrap_or(&self.generator)
    }

    fn operation(&self) -> GeneratorOperation {
        match &self.landing {
            Landing::Method { call, sent, .. } => call.operation(sent.as_ref()),
            Landing::Start => GeneratorOperation::Cursor {
                step: IteratorStep::Rewind,
                by_reference: false,
            },
            Landing::Element { .. } => GeneratorOperation::Cursor {
                step: IteratorStep::Advance,
                by_reference: false,
            },
        }
    }

    fn site(&self) -> Site {
        let mut site = Site::new(self.frame, &self.operation(), self.asked());
        let mut next = self.root.clone();
        while let Some(delegator) = next.take_if(|next| !Shared::ptr_eq(next, &self.generator)) {
            next = delegate_of(&delegator);
            site.ancestors.push(delegator);
        }
        site
    }
}

/// The generator that `object` delegates to with `yield from`.
fn delegate_of(object: &Object) -> Option<Shared<Object>> {
    state(object, |generator| match &generator.state {
        State::Delegating(_, Delegate::Generator(delegate)) => Some(delegate.clone()),
        _ => None,
    })
    .ok()
    .flatten()
}

/// The generator that delegates to `child` on behalf of `root`.
fn parent_of(root: &Shared<Object>, child: &Shared<Object>) -> Option<Shared<Object>> {
    let only = state(child, |child| match &child.delegator {
        Delegator::One(parent) => parent.upgrade(),
        _ => None,
    });
    if let Ok(Some(parent)) = only {
        return Some(parent);
    }
    let mut parent = root.clone();
    loop {
        let delegate = delegate_of(&parent)?;
        if Shared::ptr_eq(&delegate, child) {
            return Some(parent);
        }
        parent = delegate;
    }
}

/// How a suspended generator went on.
enum Outcome {
    /// Its frame is on the stack, to run from this instruction.
    Frame(usize),
    /// It has its next element already.
    Element(Element),
    Declined,
}

/// What a generator that is not running can tell without running.
enum Observed {
    Element(Element),
    Ended,
    /// It has not started.
    Created,
    Declined,
}

fn observe(object: &Object, landing: &Landing) -> Observed {
    state(object, |generator| match &generator.state {
        State::Created => Observed::Created,
        State::Returned(_) | State::Failed => Observed::Ended,
        State::Delegating(_, Delegate::Generator(_)) => {
            let leaf = generator.delegation_leaf().map(|leaf| {
                state(&leaf, |leaf| match (&leaf.state, &leaf.item) {
                    (State::Yielded(_), Some(item)) => Observed::Element(landing.element(item)),
                    _ => Observed::Declined,
                })
            });
            match leaf {
                Some(Ok(observed)) => observed,
                _ => Observed::Declined,
            }
        }
        State::Yielded(_) | State::Delegating(..) => match &generator.item {
            Some(item) => Observed::Element(landing.element(item)),
            None => Observed::Declined,
        },
        State::Ready | State::Running => Observed::Declined,
    })
    .unwrap_or(Observed::Declined)
}

/// Where a generator is that a loop is to walk from its start.
pub(crate) enum FirstRun {
    /// It has not started.
    Pending,
    /// It waits in its first `yield`.
    Over,
}

/// `None` for an object that is not a generator, and for one that `foreach`
/// refuses: it has ended, went on past its first `yield`, or runs now.
pub(crate) fn first_run(object: &Object) -> Option<FirstRun> {
    if !super::generator_object(object) {
        return None;
    }
    match observe(object, &Landing::Start) {
        Observed::Created => Some(FirstRun::Pending),
        Observed::Element(_) => state(object, |generator| generator.first_yield)
            .unwrap_or(false)
            .then_some(FirstRun::Over),
        Observed::Ended | Observed::Declined => None,
    }
}

/// What a loop walks once `generator` has run to its first `yield` for it.
pub(crate) fn walk_started(generator: &Shared<Object>) -> Walked {
    match super::class::Cursor::open(generator.clone(), false) {
        Ok(cursor) => Walked::Traversal {
            cursor: Box::new(cursor),
            mode: TraversalMode::Generator,
        },
        // It ended without an element.
        Err(_) => Walked::Nothing,
    }
}

impl Vm {
    /// `IterStart` in a request without a generator so far, over an object
    /// whose `getIterator()` is one: prepares the request for generators, so
    /// that the loop can run the instruction. `false` for any other loop.
    pub(crate) fn expects_first_generator(&mut self, source: Reg) -> Result<bool, NativeError> {
        if self.generator_releases.is_some() {
            return Ok(false);
        }
        let Value::Object(object) = self.get(source) else {
            return Ok(false);
        };
        if object.lazy().is_some() || generated_iterator(&self.code, &object).is_none() {
            return Ok(false);
        }
        self.generator_releases()?;
        Ok(true)
    }
}

impl Machine<'_> {
    /// Whether a generator's frame may go on the stack here. The debugger
    /// has its own way to stop in one. PHP resumes a generator on its native
    /// stack, so generators nested as deep as that allows go to the driver,
    /// which reports the end of the stack.
    #[inline]
    pub(crate) fn resumes_generators(&self) -> bool {
        self.echo.is_some()
            && self.stack.depth() < self.frame_limit
            && !self.nests_generators_too_deep()
    }

    #[inline]
    fn nests_generators_too_deep(&self) -> bool {
        let nested = self.stack.resumed.len();
        // Few enough for the smallest stack that PHP can run on.
        nested >= 32 && nested >= phera_value::stack::nested_calls()
    }

    #[inline]
    fn open_silences(&self) -> usize {
        self.echo.map_or(0, |echo| echo.reporter.silence())
    }

    /// The instructions that only a generator has.
    #[inline(never)]
    pub(crate) fn generator_step<const GUARDED: bool>(
        &mut self,
        instruction: Instruction,
        position: &Position,
    ) -> Step {
        let position = *position;
        match instruction {
            Instruction::Yield { dst, key, value } => {
                self.yield_looped(position, dst, (key, value))
            }
            Instruction::YieldFrom { dst, src } => self.delegate_looped(position, dst, src),
            Instruction::GeneratorStart => self.create_generator::<GUARDED>(position),
            Instruction::GeneratorReturn { src } => self.return_looped::<GUARDED>(position, src),
            _ => Step::Slow,
        }
    }

    /// `GeneratorStart`, after the arguments of a call: the caller gets the
    /// generator, which keeps the frame. The VM takes the first generator of
    /// a request, a call from native code, a constructor, and the first one
    /// that has a `finally` block.
    #[inline(never)]
    fn create_generator<const GUARDED: bool>(&mut self, position: Position) -> Step {
        let frame = position.frame;
        let (Some(releases), Some(destination)) = (self.generator_releases, frame.destination())
        else {
            return Step::Slow;
        };
        if self.stack.depth() - 1 == self.stop || frame.kind() == CallKind::Constructor {
            return Step::Slow;
        }
        // Releasing one with a `finally` block runs PHP code, which only the
        // guarded loop looks out for.
        if !GUARDED && super::has_finally(self.code.function(frame.function)) {
            return Step::Slow;
        }
        let closure = if frame.kind() == CallKind::Closure {
            match self.registers.stored_at(frame.start()) {
                Some(Some(Value::Object(closure))) => Some(closure.clone()),
                _ => return Step::Slow,
            }
        } else {
            None
        };
        self.publish(position.ip);
        let mut activation = Activation::new(frame);
        if self.stacks().suspend(&mut activation).is_err() {
            return Step::Slow;
        }
        let object = super::create(self.code, self.classes, releases, activation, closure);
        let Some(caller) = self.stack.current().copied() else {
            return Step::Slow;
        };
        self.registers
            .put(caller.base() + destination.index(), Value::Object(object));
        Step::Switched(caller.ip())
    }

    /// `IterStart` over a generator: runs it to its first `yield`.
    #[inline(never)]
    pub(crate) fn start_generated(
        &mut self,
        position: Position,
        iterator: IterId,
        source: Reg,
    ) -> Step {
        let slot = position.frame.base() + source.index();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(slot) else {
            return Step::Slow;
        };
        if !super::generator_object(object) {
            return self.start_aggregate(position, iterator, source);
        }
        if !self.resumes_generators() {
            return Step::Slow;
        }
        let object = object.clone();
        let created = match first_run(&object) {
            Some(FirstRun::Pending) => true,
            Some(FirstRun::Over) => false,
            None => return Step::Slow,
        };
        let Ok(cursor) = super::class::Cursor::open(object.clone(), false) else {
            return Step::Slow;
        };
        // The loop's `IterNext` follows. A generator that starts here gives
        // it the first element without storing it for that instruction.
        let next = created
            .then(|| self.element_landing(position, position.ip, iterator))
            .flatten();
        let loops = self.stack.current_iterators_mut();
        if !loops.is_free(iterator.0) {
            return Step::Slow;
        }
        let mut running = IteratorState::over(Walked::Traversal {
            cursor: Box::new(cursor),
            mode: TraversalMode::Generator,
        });
        running.next = usize::from(next.is_some());
        loops.insert(iterator.0, running);
        if source.index() >= self.code.function(position.frame.function).locals.len() {
            drop(self.registers.take_defined(slot));
        }
        if !created {
            self.publish(position.ip);
            return Step::Switched(position.ip);
        }
        let Some(landing) = next else {
            return self.run_to_first_yield(position.ip, object, Landing::Start);
        };
        self.run_to_first_yield(position.ip + 1, object, landing)
    }

    /// What the `IterNext` of `iterator` at `ip` waits for, if that is the
    /// instruction there.
    fn element_landing(&self, position: Position, ip: usize, iterator: IterId) -> Option<Landing> {
        let (iter, key, value, end) =
            match *self.code.instructions(position.frame.function).get(ip)? {
                Instruction::IterNext { iter, value, end } => (iter, None, value, end),
                Instruction::IterNextKeyed {
                    iter,
                    key,
                    value,
                    end,
                } => (iter, Some(key), value, end),
                _ => return None,
            };
        (iter == iterator).then_some(Landing::Element {
            iterator,
            key,
            value,
            end,
        })
    }

    /// `IterStart` of an object whose `getIterator()` is a generator: makes
    /// the generator and runs it to its first `yield`. Its frame goes on the
    /// stack once, not into the generator and back.
    ///
    /// ```php
    /// function getIterator(): Generator { foreach ($this->rows as $row) yield $row; }
    /// ```
    ///
    /// PHP lets go of the object after the first element. The generator holds
    /// it as `$this` until it ends, so the loop need not.
    #[inline(never)]
    fn start_aggregate(&mut self, position: Position, iterator: IterId, source: Reg) -> Step {
        let slot = position.frame.base() + source.index();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(slot) else {
            return Step::Slow;
        };
        let Some(releases) = self.generator_releases else {
            return Step::Slow;
        };
        let Some(function) = generated_iterator(self.code, object) else {
            return Step::Slow;
        };
        if object.lazy().is_some() || !self.resumes_generators() {
            return Step::Slow;
        }
        let Some(landing) = self.element_landing(position, position.ip, iterator) else {
            return Step::Slow;
        };
        let prefix = CallKind::Method.prefix();
        let mut frame = Frame::of_kind(function, CallKind::Method, prefix, None);
        // After its `GeneratorStart`.
        frame.set_ip(1);
        let receiver = object.clone();
        let generator = super::create(
            self.code,
            self.classes,
            releases,
            Activation::new(frame),
            None,
        );
        let Ok(cursor) = super::class::Cursor::open(generator.clone(), false) else {
            return Step::Slow;
        };
        let loops = self.stack.current_iterators_mut();
        if !loops.is_free(iterator.0) {
            return Step::Slow;
        }
        let mut running = IteratorState::over(Walked::Traversal {
            cursor: Box::new(cursor),
            mode: TraversalMode::Generator,
        });
        running.next = 1;
        loops.insert(iterator.0, running);
        if source.index() >= self.code.function(position.frame.function).locals.len() {
            drop(self.registers.take_defined(slot));
        }
        self.publish(position.ip + 1);
        let started = state(&generator, |generator| {
            generator.first_yield = true;
            generator.state = State::Running;
        });
        if started.is_err() {
            return Step::Slow;
        }
        let start = self.registers.len();
        let registers = self.code.facts(function).registers as usize;
        self.registers.grow_to(start + prefix + registers);
        self.registers.put_empty(start, Value::Object(receiver));
        self.stack.push(frame.moved_to(start + prefix));
        self.enter_resumed(1, generator, None, landing)
    }

    /// Runs a generator that has not started, for a frame that goes on at `ip`.
    pub(crate) fn run_to_first_yield(
        &mut self,
        ip: usize,
        object: Shared<Object>,
        landing: Landing,
    ) -> Step {
        self.publish(ip);
        let started = state(&object, |generator| {
            generator.first_yield = true;
            generator.state = State::Running;
            self.stacks().resume(&mut generator.activation);
            generator.activation.frame.ip()
        });
        match started {
            Ok(ip) => self.enter_resumed(ip, object, None, landing),
            Err(_) => Step::Slow,
        }
    }

    /// The loop goes on in the generator frame just put on the stack.
    #[inline]
    fn enter_resumed(
        &mut self,
        ip: usize,
        generator: Shared<Object>,
        root: Option<Shared<Object>>,
        landing: Landing,
    ) -> Step {
        let resumed = Resumed {
            frame: self.stack.depth() - 1,
            generator,
            root,
            silence: self.open_silences(),
            landing,
        };
        self.stack.resumed.push(resumed);
        if self.spend_work() {
            Step::Yield
        } else {
            Step::Switched(ip)
        }
    }

    /// `IterNext` of a `foreach` by value over a generator.
    #[inline(never)]
    pub(crate) fn next_generated<const GUARDED: bool>(
        &mut self,
        position: Position,
        iterator: IterId,
        (key, value): (Option<Reg>, Reg),
        end: Target,
    ) -> Step {
        let Some(running) = self
            .stack
            .current_iterators_present()
            .and_then(|loops| loops.get_mut(iterator.0))
        else {
            return Step::Slow;
        };
        let started = running.has_started();
        let Walked::Traversal {
            cursor,
            mode: TraversalMode::Generator,
        } = &running.walked
        else {
            return Step::Slow;
        };
        let Some(object) = cursor.generator() else {
            return Step::Slow;
        };
        // A variable that is a reference is assigned to as such.
        let base = position.frame.base();
        let is_reference = |register: Reg| {
            matches!(
                self.registers.stored_at(base + register.index()),
                Some(Some(Value::Reference(_)))
            )
        };
        if is_reference(value) || key.is_some_and(is_reference) {
            return Step::Slow;
        }
        if started && self.echo.is_some() {
            if !GUARDED
                && !self.count_instructions
                && let Some(ip) = batch::resume(
                    self.code,
                    object,
                    self.registers,
                    position,
                    position.ip,
                    Consumer::Foreach { value, key },
                    &mut self.work,
                )
            {
                return self.finish_generator_batch(ip);
            }
            let mut executed = 0;
            let registers = &mut *self.registers;
            let take = |item: &Item| {
                registers.put(base + value.index(), crate::fast::duplicate(&item.value));
                if let Some(key) = key {
                    registers.put(base + key.index(), crate::fast::duplicate(&item.key));
                }
            };
            let input = &Value::Null;
            let progress = match GUARDED && self.ids.has_due() {
                true => in_place::resume::<true>(self.code, object, input, &mut executed, take),
                false => in_place::resume::<false>(self.code, object, input, &mut executed, take),
            };
            if self.count_instructions {
                self.executed += executed;
            }
            if matches!(progress, Progress::Yielded) {
                return Step::Done(position.ip);
            }
            if matches!(progress, Progress::Returning)
                && in_place::finish::<GUARDED>(self.code, self.ids, object)
            {
                if self.count_instructions {
                    self.executed += 1;
                }
                let landing = Landing::Element {
                    iterator,
                    key,
                    value,
                    end,
                };
                let ip = self.land_here(position.ip, landing, None);
                // A destructor that is due runs with the caller there.
                self.publish(ip);
                return Step::Switched(ip);
            }
        }
        let object = object.clone();
        let landing = Landing::Element {
            iterator,
            key,
            value,
            end,
        };
        if started {
            return self.advance::<GUARDED>(position.ip, object, &Value::Null, landing);
        }
        let first = match observe(&object, &landing) {
            Observed::Element(element) => Some(element),
            Observed::Ended => None,
            _ => return Step::Slow,
        };
        running.next = 1;
        Step::Done(self.land_here(position.ip, landing, first))
    }

    /// Gives the running frame, which goes on at `ip`, its element.
    #[inline]
    fn land_here(&mut self, ip: usize, landing: Landing, element: Option<Element>) -> usize {
        self.publish(ip);
        self.stacks().land(landing, element)
    }

    /// Resumes a generator that has started, for the running frame, which
    /// goes on at `ip`.
    #[inline]
    fn advance<const GUARDED: bool>(
        &mut self,
        ip: usize,
        object: Shared<Object>,
        sent: &Value,
        landing: Landing,
    ) -> Step {
        if !self.resumes_generators() {
            return Step::Slow;
        }
        self.publish(ip);
        let mut leaf = None;
        let outcome = state(&object, |generator| {
            let outcome = match &generator.state {
                State::Delegating(_, Delegate::Generator(_)) => {
                    let Some(delegate) = generator.delegation_leaf() else {
                        return Outcome::Declined;
                    };
                    let outcome = state(&delegate, |generator| {
                        self.resume_generator::<GUARDED>(generator, sent, &landing)
                    });
                    leaf = Some(delegate);
                    outcome.unwrap_or(Outcome::Declined)
                }
                _ => self.resume_generator::<GUARDED>(generator, sent, &landing),
            };
            if !matches!(outcome, Outcome::Declined) {
                generator.first_yield = false;
            }
            outcome
        });
        match outcome {
            Ok(Outcome::Frame(ip)) => {
                let (generator, root) = match leaf {
                    Some(leaf) => (leaf, Some(object)),
                    None => (object, None),
                };
                self.enter_resumed(ip, generator, root, landing)
            }
            Ok(Outcome::Element(element)) => Step::Done(self.stacks().land(landing, Some(element))),
            _ => Step::Slow,
        }
    }

    /// Resumes a generator that waits in a `yield`, or in a `yield from` of
    /// an array.
    #[inline]
    fn resume_generator<const GUARDED: bool>(
        &mut self,
        generator: &mut Generator,
        sent: &Value,
        landing: &Landing,
    ) -> Outcome {
        if generator.activation.is_silenced() {
            return Outcome::Declined;
        }
        match &mut generator.state {
            State::Yielded(received) => {
                let received = *received;
                bind_sent(self.code, &mut generator.activation, received, sent);
            }
            // It went on in place, up to an instruction that needs the frame.
            State::Ready => {}
            State::Delegating(received, Delegate::Array { values, position }) => {
                if let Some(item) = next_array_item(values, position) {
                    let element = landing.element(&item);
                    generator.item = Some(item);
                    return Outcome::Element(element);
                }
                let received = *received;
                bind_sent(self.code, &mut generator.activation, received, &Value::Null);
            }
            _ => return Outcome::Declined,
        }
        generator.state = State::Running;
        let ip = generator.activation.frame.ip();
        self.stacks().resume(&mut generator.activation);
        Outcome::Frame(ip)
    }

    /// `Yield` of a generator the loop resumed: its caller goes on.
    #[inline]
    fn yield_looped(
        &mut self,
        position: Position,
        destination: Reg,
        (key, value): (Option<Reg>, Option<Reg>),
    ) -> Step {
        let base = position.frame.base();
        let Some(resumed) = self.stack.end_looped() else {
            return Step::Slow;
        };
        if self.open_silences() != resumed.silence {
            self.stack.resumed.push(resumed);
            return Step::Slow;
        }
        self.publish(position.ip);
        let element = state(&resumed.generator, |generator| {
            let value = match value {
                None => Value::Null,
                Some(source) => match self.registers.stored_at(base + source.index())? {
                    Some(value) if !value.is_reference() => {
                        // By reference it is a notice.
                        if generator.reference {
                            return None;
                        }
                        crate::fast::duplicate(value)
                    }
                    Some(value) if generator.reference => value.clone(),
                    Some(value) => value.deref().clone(),
                    None => return None,
                },
            };
            let key = match key {
                None => None,
                Some(source) => Some(
                    self.registers
                        .stored_at(base + source.index())?
                        .as_ref()?
                        .deref()
                        .clone(),
                ),
            };
            self.stacks().suspend(&mut generator.activation).ok()?;
            generator.publish(key, value);
            generator.state = State::Yielded(destination);
            generator
                .item
                .as_ref()
                .map(|item| resumed.landing.element(item))
        });
        let Ok(Some(element)) = element else {
            self.stack.resumed.push(resumed);
            return Step::Slow;
        };
        let ip = self.stacks().land(resumed.landing, Some(element));
        Step::Switched(ip)
    }

    /// `GeneratorReturn` of a generator the loop resumed.
    #[inline(never)]
    fn return_looped<const GUARDED: bool>(&mut self, position: Position, source: Reg) -> Step {
        let frame = position.frame;
        let start = frame.start();
        if frame.has_side_state() || self.stack.has_calls_from(start) {
            return Step::Slow;
        }
        let Some(resumed) = self.stack.end_looped() else {
            return Step::Slow;
        };
        let parent = resumed
            .root
            .as_ref()
            .map(|root| parent_of(root, &resumed.generator));
        let goes_on = match &parent {
            None => true,
            Some(None) => false,
            Some(Some(parent)) => {
                state(parent, |parent| !parent.activation.is_silenced()).unwrap_or(false)
            }
        };
        let slot = frame.base() + source.index();
        let value = match self.registers.stored_at(slot) {
            Some(Some(value)) if goes_on && self.open_silences() == resumed.silence => {
                value.deref().clone()
            }
            _ => {
                self.stack.resumed.push(resumed);
                return Step::Slow;
            }
        };
        self.stack.pop_for_return();
        if GUARDED {
            self.registers.release_frame(self.ids, start, frame.base());
        } else {
            self.registers.release_returned(start, frame.base());
        }
        let result = parent.is_some().then(|| value.clone());
        let _ = state(&resumed.generator, |generator| {
            generator.state = State::Returned(value);
        });
        let Some(parent) = parent.flatten() else {
            let ip = self.stacks().land(resumed.landing, None);
            // A destructor that is due runs with the caller there.
            self.publish(ip);
            return Step::Switched(ip);
        };
        let entered = state(&parent, |generator| {
            let received = generator.leave_delegate();
            if let Some(received) = received {
                bind_sent(
                    self.code,
                    &mut generator.activation,
                    received,
                    &result.unwrap_or_default(),
                );
            }
            self.stacks().resume(&mut generator.activation);
            generator.activation.frame.ip()
        })
        .unwrap_or_default();
        self.stack.resumed.push(resumed.on_behalf(parent));
        Step::Switched(entered)
    }

    /// `YieldFrom` of an array or of a generator that has not started, in a
    /// generator the loop resumed.
    #[inline(never)]
    fn delegate_looped(&mut self, position: Position, destination: Reg, source: Reg) -> Step {
        let slot = position.frame.base() + source.index();
        let delegate = match self.registers.stored_at(slot) {
            Some(Some(Value::Array(values))) => {
                let Some(position) = values.first_position() else {
                    return Step::Slow;
                };
                Delegate::Array {
                    values: values.clone(),
                    position: Some(position),
                }
            }
            Some(Some(Value::Object(object)))
                if super::generator_object(object)
                    && matches!(observe(object, &Landing::Start), Observed::Created) =>
            {
                Delegate::Generator(object.clone())
            }
            _ => return Step::Slow,
        };
        let Some(resumed) = self.stack.end_looped() else {
            return Step::Slow;
        };
        if self.open_silences() != resumed.silence {
            self.stack.resumed.push(resumed);
            return Step::Slow;
        }
        if source.index() >= self.code.function(position.frame.function).locals.len() {
            drop(self.registers.take_defined(slot));
        }
        self.publish(position.ip);
        let mut child = None;
        let element = state(&resumed.generator, |generator| {
            self.stacks().suspend(&mut generator.activation).ok()?;
            generator.state = State::Delegating(destination, delegate);
            match &mut generator.state {
                State::Delegating(_, Delegate::Array { values, position }) => {
                    generator.item = next_array_item(values, position);
                }
                State::Delegating(_, Delegate::Generator(delegate)) => {
                    child = Some(delegate.clone());
                }
                _ => {}
            }
            generator
                .item
                .as_ref()
                .filter(|_| child.is_none())
                .map(|item| resumed.landing.element(item))
        })
        .ok()
        .flatten();
        let Some(child) = child else {
            let ip = self.stacks().land(resumed.landing, element);
            return Step::Switched(ip);
        };
        // The first `yield` of the delegate is the element.
        let root = resumed.asked().clone();
        let _ = state(&root, |root| root.leaf = Some(Shared::downgrade(&child)));
        let ip = state(&child, |generator| {
            generator.delegated_by(&resumed.generator);
            // Starting a fresh child through yield from does not count
            // as rewinding the child itself.
            generator.state = State::Running;
            self.stacks().resume(&mut generator.activation);
            generator.activation.frame.ip()
        })
        .unwrap_or_default();
        self.stack.resumed.push(Resumed {
            frame: resumed.frame,
            generator: child,
            root: Some(root),
            silence: resumed.silence,
            landing: resumed.landing,
        });
        if self.spend_work() {
            Step::Yield
        } else {
            Step::Switched(ip)
        }
    }

    fn finish_generator_batch(&mut self, ip: usize) -> Step {
        if self.work >= crate::calls::execution_loop::YIELD_AFTER_STEPS {
            self.publish(ip);
            self.work = 0;
            Step::Yield
        } else {
            Step::Done(ip)
        }
    }

    /// `$generator->next()` and the other methods that a `foreach` uses, and
    /// `send()`. The caller goes on at `after`; `None` leaves the call to
    /// the general sequence, with nothing changed.
    #[inline(never)]
    pub(crate) fn call_generator<const GUARDED: bool>(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        call: MethodCall,
        receiver: usize,
        destination: Reg,
    ) -> Option<Step> {
        if !self.resumes_generators() {
            return None;
        }
        // Site resolution already checked the arity. Only send has an operand.
        let argument = match call {
            MethodCall::Send => Some(site_arguments.get(site.first_argument as usize)?.register()),
            _ => None,
        };
        let after = site.after.index();
        let taken = site.receiver_taken;
        if !GUARDED
            && !self.count_instructions
            && !taken
            && !site.this
            && let Some(input) = argument
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
        {
            let object = object.clone();
            let consumer = Consumer::Send {
                input,
                result: destination,
                receiver: site.receiver,
            };
            if let Some(ip) = batch::resume(
                self.code,
                &object,
                self.registers,
                position,
                after,
                consumer,
                &mut self.work,
            ) {
                return Some(self.finish_generator_batch(ip));
            }
        }
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return None;
        };
        let sent = match argument {
            Some(argument) => Some(
                self.registers
                    .stored_at(position.frame.base() + argument.index())?
                    .as_ref()?
                    .deref()
                    .clone(),
            ),
            None => None,
        };
        let result = match call {
            MethodCall::Valid | MethodCall::Current | MethodCall::Key => {
                state(object, |generator| {
                    match (&generator.state, &generator.item) {
                        (State::Yielded(_), Some(item)) => Some(match call {
                            MethodCall::Valid => Value::Bool(true),
                            MethodCall::Current => item.value.deref().clone(),
                            _ => item.key.deref().clone(),
                        }),
                        _ => None,
                    }
                })
                .unwrap_or(None)
            }
            MethodCall::Next | MethodCall::Send => {
                let mut executed = 0;
                let input = sent.as_ref().unwrap_or(&Value::Null);
                let mut result = Value::Null;
                let take = |item: &Item| {
                    if call == MethodCall::Send {
                        result = match &item.value {
                            Value::Reference(_) => item.value.deref().clone(),
                            value => value.duplicate(),
                        };
                    }
                };
                let progress = match GUARDED && self.ids.has_due() {
                    true => in_place::resume::<true>(self.code, object, input, &mut executed, take),
                    false => {
                        in_place::resume::<false>(self.code, object, input, &mut executed, take)
                    }
                };
                if self.count_instructions {
                    self.executed += executed;
                }
                if matches!(progress, Progress::Yielded) {
                    Some(result)
                } else if matches!(progress, Progress::Returning)
                    && in_place::finish::<GUARDED>(self.code, self.ids, object)
                {
                    if self.count_instructions {
                        self.executed += 1;
                    }
                    Some(Value::Null)
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(result) = result {
            let slot = self.stack.current()?.base() + destination.index();
            let taken = taken
                .then(|| self.registers.take_defined(receiver))
                .flatten();
            self.registers.put(slot, result);
            drop(taken);
            return Some(Step::Done(after));
        }
        let object = object.clone();
        let landing = Landing::Method {
            call,
            sent: sent.clone(),
            destination,
        };
        if matches!(call, MethodCall::Next | MethodCall::Send)
            && state(&object, Generator::has_stopped).unwrap_or(false)
        {
            return self.go_on::<GUARDED>(after, object, taken.then_some(receiver), sent, landing);
        }
        let observed = observe(&object, &landing);
        let created = matches!(observed, Observed::Created);
        let observed = match (call, observed) {
            (MethodCall::Next | MethodCall::Send, Observed::Element(_)) => None,
            (MethodCall::Rewind, Observed::Element(element))
                if state(&object, |generator| generator.first_yield).unwrap_or(false) =>
            {
                Some(Some(element))
            }
            (
                MethodCall::Valid | MethodCall::Current | MethodCall::Key,
                Observed::Element(element),
            ) => Some(Some(element)),
            (MethodCall::Rewind | MethodCall::Next | MethodCall::Send, _) if !created => {
                return None;
            }
            (MethodCall::Next | MethodCall::Send, Observed::Created) => return None,
            (_, Observed::Created) => None,
            (_, Observed::Ended) => Some(None),
            _ => return None,
        };
        let restored = taken
            .then(|| self.registers.take_defined(receiver))
            .flatten();
        if let Some(element) = observed {
            let ip = self.land_here(after, landing, element);
            drop(restored);
            return Some(Step::Done(ip));
        }
        if created {
            return Some(self.run_to_first_yield(after, object, landing));
        }
        if let Some(object) = restored {
            self.registers.put(receiver, object);
        }
        self.go_on::<GUARDED>(after, object, taken.then_some(receiver), sent, landing)
    }

    /// `next()` or `send()` of a generator that has started. `taken` is the
    /// register of a receiver that the call uses up.
    fn go_on<const GUARDED: bool>(
        &mut self,
        after: usize,
        object: Shared<Object>,
        taken: Option<usize>,
        sent: Option<Value>,
        landing: Landing,
    ) -> Option<Step> {
        let receiver =
            taken.and_then(|receiver| Some((receiver, self.registers.take_defined(receiver)?)));
        let step = self.advance::<GUARDED>(after, object, &sent.unwrap_or_default(), landing);
        if matches!(step, Step::Slow) {
            if let Some((receiver, object)) = receiver {
                self.registers.put(receiver, object);
            }
            return None;
        }
        Some(step)
    }
}

/// The `getIterator()` that a loop over `object` calls, when it is a generator
/// that the interpreter loop may enter, as
/// [`crate::classes::offsets::plain_engine_method`] says of other methods.
/// One with a `finally` block is left to the VM, as in
/// [`Machine::create_generator`].
fn generated_iterator(
    code: &crate::code_table::CodeTable,
    object: &Object,
) -> Option<FunctionIndex> {
    let class = object.class.as_any().downcast_ref::<Class>()?;
    let walks_itself = class
        .hooks
        .as_ref()
        .is_some_and(|hooks| hooks.iterator.is_some());
    if walks_itself || !class.operations.has(ClassOperations::AGGREGATE) {
        return None;
    }
    let method = class.methods.get("getiterator")?;
    let MethodBody::User(function) = method.body else {
        return None;
    };
    if method.visibility != Visibility::Public || method.is_abstract || method.is_static {
        return None;
    }
    let (facts, body) = (code.facts(function), code.function(function));
    (body.is_generator
        && !body.returns_reference
        && facts.shape == FunctionShape::Plain
        && facts.parameters == 0
        && matches!(body.instructions.first(), Some(Instruction::GeneratorStart))
        && !super::has_finally(body))
    .then_some(function)
}

/// Stores what the `yield` that a generator waits in evaluates to. A `yield`
/// that is a statement clears its result at once, so that step is taken too.
#[inline]
fn bind_sent(
    code: &crate::code_table::CodeTable,
    activation: &mut Activation,
    received: Reg,
    sent: &Value,
) {
    let ip = activation.frame.ip();
    let discards = matches!(
        code.instructions(activation.frame.function).get(ip),
        Some(Instruction::Clear { reg }) if *reg == received
    );
    if discards {
        activation.frame.set_ip(ip + 1);
        activation.clear_result(received);
    } else {
        let _ = activation.set_result(received, crate::fast::duplicate(sent));
    }
}

impl Generator {
    /// Whether it went on in place and stopped, or its `yield from` has ended:
    /// it has its input already.
    fn has_stopped(&mut self) -> bool {
        match &self.state {
            State::Ready => true,
            State::Delegating(_, Delegate::Generator(_)) => {
                self.delegation_leaf().is_some_and(|leaf| {
                    matches!(
                        state(&leaf, |leaf| matches!(leaf.state, State::Ready)),
                        Ok(true)
                    )
                })
            }
            _ => false,
        }
    }

    /// Ends the `yield from`: the register that receives its result.
    fn leave_delegate(&mut self) -> Option<Reg> {
        match std::mem::replace(&mut self.state, State::Running) {
            State::Delegating(received, delegate) => {
                if let Delegate::Generator(delegate) = &delegate {
                    self.keep_last_element_of(delegate);
                }
                Some(received)
            }
            _ => None,
        }
    }
}

impl Resumed {
    /// The same request, now that `parent` runs for it.
    fn on_behalf(self, parent: Shared<Object>) -> Self {
        let root = self.root.filter(|root| !Shared::ptr_eq(root, &parent));
        if let Some(root) = &root {
            let _ = state(root, |root| root.leaf = Some(Shared::downgrade(&parent)));
        }
        Self {
            generator: parent,
            root,
            ..self
        }
    }
}

/// The steps that need the whole VM.
impl Vm {
    pub(crate) fn runs_looped_generator(&self) -> bool {
        self.call_stack.runs_looped()
    }

    /// The element of a `yield` that the VM ran in a looped generator.
    #[cold]
    pub(crate) fn land_suspension(&mut self) -> Result<(), NativeError> {
        let (
            Some(Suspension::Yield {
                destination,
                key,
                value,
            }),
            Some(resumed),
        ) = (
            self.generator_suspension.take(),
            self.call_stack.end_looped(),
        )
        else {
            return Err(internal_error!("suspension of a looped generator"));
        };
        let element = state(&resumed.generator, |generator| {
            self.suspend_generator_frame(&mut generator.activation, resumed.silence)?;
            generator.publish(key, value);
            generator.state = State::Yielded(destination);
            Ok::<_, NativeError>(
                generator
                    .item
                    .as_ref()
                    .map(|item| resumed.landing.element(item)),
            )
        })??;
        self.land(resumed.landing, element);
        Ok(())
    }

    fn land(&mut self, landing: Landing, element: Option<Element>) {
        let ip = self.stacks().land(landing, element);
        if let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(ip);
        }
    }

    /// `return` of a generator, looped or not.
    #[cold]
    pub(crate) fn finish_generator(
        &mut self,
        value: Value,
        stop: usize,
    ) -> Result<Option<Value>, NativeError> {
        let Some(resumed) = self.call_stack.end_looped() else {
            return self.finish_return_value(value, stop);
        };
        self.finish_return_value(value.clone(), stop)?;
        self.diagnostic_reporter.suspend_silence(resumed.silence);
        let parent = resumed
            .root
            .as_ref()
            .and_then(|root| parent_of(root, &resumed.generator));
        state(&resumed.generator, |generator| {
            generator.state = State::Returned(value.clone());
        })?;
        let Some(parent) = parent else {
            self.land(resumed.landing, None);
            return Ok(None);
        };
        self.resume_parent(resumed, parent, Some(value))?;
        Ok(None)
    }

    /// Puts the generator back on the stack whose `yield from` ended: with
    /// `result`, or to throw there.
    fn resume_parent(
        &mut self,
        resumed: Resumed,
        parent: Shared<Object>,
        result: Option<Value>,
    ) -> Result<(), NativeError> {
        state(&parent, |generator| {
            if let (Some(received), Some(result)) = (generator.leave_delegate(), result) {
                generator.activation.set_result(received, result)?;
            }
            self.restore_generator_frame(&mut generator.activation);
            Ok::<_, NativeError>(())
        })??;
        self.call_stack.resumed.push(resumed.on_behalf(parent));
        Ok(())
    }

    /// The exception left the frame at the depth the stack has now. If it
    /// was a looped generator's, that generator has ended, and the exception
    /// goes on where it was delegated to.
    #[inline(always)]
    pub(crate) fn fail_looped_generator(&mut self) -> Result<(), NativeError> {
        let depth = self.call_stack.depth();
        match self.call_stack.resumed.last() {
            Some(resumed) if resumed.frame == depth => self.fail_resumed(),
            _ => Ok(()),
        }
    }

    #[cold]
    #[inline(never)]
    fn fail_resumed(&mut self) -> Result<(), NativeError> {
        let Some(resumed) = self.call_stack.resumed.pop() else {
            return Ok(());
        };
        self.diagnostic_reporter.suspend_silence(resumed.silence);
        let parent = resumed
            .root
            .as_ref()
            .and_then(|root| parent_of(root, &resumed.generator));
        state(&resumed.generator, |generator| {
            generator.state = State::Failed;
        })?;
        match parent {
            Some(parent) => self.resume_parent(resumed, parent, None),
            None => Ok(()),
        }
    }

    /// `yield from` in a looped generator, where the loop does not take it.
    /// The driver runs the delegate to its first element.
    pub(crate) async fn delegate_from_looped(
        &mut self,
        destination: Reg,
        source: Reg,
    ) -> Result<(), NativeError> {
        let value = self.read_local(source);
        self.discard_generator_temporary(source);
        let delegate = self.generator_delegate_source(value).await?;
        let Some(resumed) = self.call_stack.end_looped() else {
            return Err(internal_error!("delegation of a looped generator"));
        };
        let motion = match &delegate {
            Delegate::Generator(child) => {
                if let Err(error) = accept_delegate(&resumed.generator, child) {
                    self.call_stack.resumed.push(resumed);
                    return Err(error);
                }
                Motion::Observe
            }
            _ => Motion::Advance(Input::Begin),
        };
        state(&resumed.generator, |generator| {
            self.suspend_generator_frame(&mut generator.activation, resumed.silence)?;
            generator.state = State::Delegating(destination, delegate);
            Ok::<_, NativeError>(())
        })??;
        let asked = resumed.asked().clone();
        self.call_stack.enter_callback();
        self.generator_traces.push(Site::new(
            self.call_stack.depth(),
            &resumed.operation(),
            &asked,
        ));
        let result = self.drive_generator(asked, motion).await;
        self.generator_traces.pop();
        self.call_stack.leave_callback();
        let element = match observe(&*result?, &resumed.landing) {
            Observed::Element(element) => Some(element),
            _ => None,
        };
        self.land(resumed.landing, element);
        Ok(())
    }
}
