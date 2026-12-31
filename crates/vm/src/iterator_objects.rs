//! A `foreach` by value over an object whose iterator methods are PHP code.
//!
//! ```php
//! foreach ($rows as $key => $row) { ... }
//! // before the first round:  getIterator()?, rewind(), valid()
//! // each round:              current(), key(), then the body, next(), valid()
//! ```
//!
//! The instructions of such a loop do one step at a time, and this module
//! says which step comes next. A step is a method whose result the loop
//! waits for. The interpreter loop calls it as it calls any other method
//! (`calls::fast_iterators`): the frame's result goes to the loop's
//! temporary, and its return runs the same `IterNext` again, which goes on
//! from the [`Stage`] it left. So nothing waits on the Rust stack while a
//! method runs, and any step can also be the VM's ([`Vm::next_iterated`]).
//!
//! When `getIterator()` returned a generator, running that to its first
//! `yield` is a step too. PHP lets go of the object after it:
//!
//! ```php
//! function getIterator(): Traversable { return ($this->rows)(); }
//! ```

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{IterId, Reg, Target};
use phera_extension_api::{Context as _, NativeError};
use phera_value::{Object, Value, to_bool};

use crate::Vm;
use crate::calls::frame::{IteratorState, Walked};
use crate::calls::leaf_methods::LeafMethod;
use crate::classes::offsets::plain_engine_method;
use crate::classes::operations::ClassOperations;
use crate::classes::{Class, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::traversal::aggregated;

/// A method that PHP calls for a `foreach`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IteratorMethod {
    GetIterator,
    Rewind,
    Valid,
    Next,
    Current,
    Key,
}

impl IteratorMethod {
    const ALL: [Self; 6] = [
        Self::GetIterator,
        Self::Rewind,
        Self::Valid,
        Self::Next,
        Self::Current,
        Self::Key,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::GetIterator => "getIterator",
            Self::Rewind => "rewind",
            Self::Valid => "valid",
            Self::Next => "next",
            Self::Current => "current",
            Self::Key => "key",
        }
    }

    /// The name in a class's method table.
    fn key(self) -> &'static str {
        match self {
            Self::GetIterator => "getiterator",
            method => method.name(),
        }
    }
}

/// What a class has for `foreach`: which of its iterator methods the
/// interpreter loop may enter. Made for the first loop over an object of
/// the class.
pub(crate) struct IteratorPlan {
    functions: [Option<FunctionIndex>; IteratorMethod::ALL.len()],
    /// The same methods where they need no frame.
    leaves: [Option<LeafMethod>; IteratorMethod::ALL.len()],
    first: IteratorMethod,
}

impl IteratorPlan {
    /// The plan of `class`; `None` when a native cursor walks its objects,
    /// or when none of its iterator methods is PHP code to enter.
    fn of(code: &CodeTable, classes: &ClassTable, class: &Class) -> Option<Rc<Self>> {
        if class
            .hooks
            .as_ref()
            .is_some_and(|hooks| hooks.iterator.is_some())
        {
            return None;
        }
        let first = if class.operations.has(ClassOperations::ITERATOR) {
            IteratorMethod::Rewind
        } else if class.operations.has(ClassOperations::AGGREGATE) {
            IteratorMethod::GetIterator
        } else {
            return None;
        };
        let functions = IteratorMethod::ALL.map(|method| {
            let starts = method == IteratorMethod::GetIterator;
            if starts != (first == IteratorMethod::GetIterator) {
                return None;
            }
            plain_engine_method(code, class.methods.get(method.key())?, 0)
        });
        functions.iter().any(Option::is_some).then(|| {
            let leaves =
                functions.map(|function| LeafMethod::resolve(code, classes, function?, class));
            Rc::new(Self {
                functions,
                leaves,
                first,
            })
        })
    }

    /// The function of `method`, when the interpreter loop may enter it.
    #[inline(always)]
    pub(crate) fn function(&self, method: IteratorMethod) -> Option<FunctionIndex> {
        self.functions[method as usize]
    }

    /// The body of `method`, when it needs no frame.
    #[inline(always)]
    pub(crate) fn leaf(&self, method: IteratorMethod) -> Option<&LeafMethod> {
        self.leaves[method as usize].as_ref()
    }
}

/// Where a loop is between two instructions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stage {
    /// In its body, which ran for the element read last.
    Body,
    /// This method is to be called.
    Calls(IteratorMethod),
    /// This method runs, or has returned: its result is in the loop's
    /// temporary.
    Awaits(IteratorMethod),
    /// `getIterator()` has returned: [`IteratorLoop::value`] is to be opened.
    Opens,
    /// That was a generator, which has run to its first `yield`, or ended.
    Runs,
    /// The element and its key are read, and are to be assigned.
    Ready,
}

/// What a loop does next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Round {
    Call(IteratorMethod),
    Open,
    Element,
    End,
}

impl Round {
    /// The stage of a loop that has yet to do this.
    pub(crate) fn pending(self) -> Stage {
        match self {
            Self::Call(method) => Stage::Calls(method),
            Self::Open => Stage::Opens,
            Self::Element => Stage::Ready,
            // `valid()` again would be seen; a loop that ended asks nothing.
            Self::End => Stage::Body,
        }
    }
}

/// A running loop over an object with PHP iterator methods.
pub(crate) struct IteratorLoop {
    pub(crate) object: Shared<Object>,
    /// What `getIterator()` was called on. PHP lets go of it after the first
    /// `valid()`.
    aggregate: Option<Shared<Object>>,
    pub(crate) plan: Rc<IteratorPlan>,
    pub(crate) stage: Stage,
    /// The element, held while `key()` runs: PHP assigns both after it.
    pub(crate) value: Value,
    pub(crate) key: Value,
}

impl IteratorLoop {
    /// A loop over `object` that has called nothing yet. `None` for an
    /// object that is not walked by calling PHP methods, and for one that is
    /// still to be initialized (a lazy object).
    pub(crate) fn start(
        (code, classes): (&CodeTable, &ClassTable),
        object: &Shared<Object>,
    ) -> Option<Box<Self>> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let plan = class
            .iterator_plan
            .get_or_init(|| IteratorPlan::of(code, classes, class))
            .as_ref()?;
        if object.lazy().is_some() {
            return None;
        }
        Some(Box::new(Self {
            object: object.clone(),
            aggregate: None,
            plan: plan.clone(),
            stage: Stage::Calls(plan.first),
            value: Value::Null,
            key: Value::Null,
        }))
    }

    /// The loop over what `getIterator()` returned, when that is an iterator
    /// with PHP methods itself.
    pub(crate) fn opened(&self, tables: (&CodeTable, &ClassTable)) -> Option<Box<Self>> {
        let returned = self.value.deref();
        let Value::Object(iterator) = &*returned else {
            return None;
        };
        let mut opened = Self::start(tables, iterator).filter(|walk| !walk.is_aggregate())?;
        opened.aggregate = Some(self.object.clone());
        Some(opened)
    }

    /// The loop over the generator that `getIterator()` returned, once that
    /// has run to its first `yield`.
    pub(crate) fn running_generator(&self) -> Option<IteratorState> {
        let Value::Object(generator) = &self.value else {
            return None;
        };
        Some(IteratorState::over(crate::generators::walk_started(
            generator,
        )))
    }

    /// Whether the loop starts with `getIterator()`. It then has the only
    /// use of its subject.
    pub(crate) fn is_aggregate(&self) -> bool {
        self.plan.first == IteratorMethod::GetIterator
    }

    /// What follows on `method`, which returned `result`.
    #[inline(always)]
    pub(crate) fn answer(&mut self, method: IteratorMethod, result: Value, keyed: bool) -> Round {
        match method {
            IteratorMethod::GetIterator => {
                self.value = result;
                Round::Open
            }
            IteratorMethod::Rewind | IteratorMethod::Next => {
                drop(result);
                Round::Call(IteratorMethod::Valid)
            }
            IteratorMethod::Valid => {
                if self.aggregate.is_some() {
                    self.aggregate = None;
                }
                match is_true(&result) {
                    true => Round::Call(IteratorMethod::Current),
                    false => Round::End,
                }
            }
            IteratorMethod::Current => {
                self.value = crate::iteration::owned_value(result);
                match keyed {
                    true => Round::Call(IteratorMethod::Key),
                    false => Round::Element,
                }
            }
            IteratorMethod::Key => {
                self.key = crate::iteration::owned_value(result);
                Round::Element
            }
        }
    }
}

#[inline(always)]
fn is_true(value: &Value) -> bool {
    match value {
        Value::Boolean(value) => value.get(),
        value => to_bool(&value.deref()),
    }
}

/// Whether a loop over `object` starts with `getIterator()`, a PHP method.
pub(crate) fn is_aggregate(object: &Object) -> bool {
    object
        .class
        .as_any()
        .downcast_ref::<Class>()
        .is_some_and(|class| class.operations.has(ClassOperations::AGGREGATE))
}

impl Vm {
    /// `IterNext` of a loop over an object with PHP iterator methods, from
    /// wherever the interpreter loop left it. `false` for any other loop.
    pub(crate) async fn next_iterated(
        &mut self,
        iterator: IterId,
        key: Option<Reg>,
        destination: Reg,
        end: Target,
    ) -> Result<bool, NativeError> {
        let stage = match self.iterator_loop(iterator) {
            Some(walk) => walk.stage,
            None => return Ok(false),
        };
        if stage == Stage::Runs {
            let running = self
                .required_loop(iterator)?
                .running_generator()
                .ok_or_else(|| internal_error!("missing generator of a loop"))?;
            self.repeat_instruction();
            self.call_stack
                .current_iterators_mut()
                .insert(iterator.0, running);
            return Ok(true);
        }
        let mut round = match stage {
            Stage::Body => Round::Call(IteratorMethod::Next),
            Stage::Calls(method) => Round::Call(method),
            Stage::Opens | Stage::Runs => Round::Open,
            Stage::Ready => Round::Element,
            Stage::Awaits(method) => {
                let answer = self.take_local(Reg(iterator.0));
                self.required_loop(iterator)?
                    .answer(method, answer, key.is_some())
            }
        };
        loop {
            if self.destructors_due() {
                // A result that nothing else held. Its destructor runs now,
                // then this instruction continues with the next operation.
                self.required_loop(iterator)?.stage = round.pending();
                if round == Round::End {
                    self.jump(end)?;
                } else {
                    self.repeat_instruction();
                }
                return Ok(true);
            }
            match round {
                Round::Call(method) => {
                    let object = self.required_loop(iterator)?.object.clone();
                    let answer = self
                        .call_protocol_method(object, method.name(), Vec::new())
                        .await?;
                    round = self
                        .required_loop(iterator)?
                        .answer(method, answer, key.is_some());
                }
                Round::Open => {
                    // `getIterator()` answers what a native cursor walks, or
                    // another aggregate: the loop then goes on with that.
                    self.repeat_instruction();
                    let walk = self.required_loop(iterator)?;
                    let returned = std::mem::take(&mut walk.value);
                    let opened = aggregated(&walk.object, &returned)?;
                    drop(returned);
                    let cursor = self.make_traversal(opened, false).await?;
                    self.begin_traversal(iterator, cursor, false).await?;
                    return Ok(true);
                }
                Round::Element => {
                    let walk = self.required_loop(iterator)?;
                    walk.stage = Stage::Body;
                    let element = std::mem::take(&mut walk.value);
                    let index = std::mem::take(&mut walk.key);
                    self.set_iteration_target(destination, element)?;
                    if let Some(key) = key {
                        self.set_iteration_target(key, index)?;
                    }
                    return Ok(true);
                }
                Round::End => {
                    self.jump(end)?;
                    return Ok(true);
                }
            }
        }
    }

    /// Starts a loop over `object` when its iterator methods are PHP code.
    /// The first `IterNext` calls them.
    pub(crate) fn start_iterated(&mut self, iterator: IterId, object: &Shared<Object>) -> bool {
        let Some(walk) = IteratorLoop::start((&self.code, &self.classes), object) else {
            return false;
        };
        self.call_stack
            .current_iterators_mut()
            .insert(iterator.0, IteratorState::over(Walked::Iterator(walk)));
        true
    }

    fn iterator_loop(&mut self, iterator: IterId) -> Option<&mut IteratorLoop> {
        match &mut self
            .call_stack
            .current_iterators_mut()
            .get_mut(iterator.0)?
            .walked
        {
            Walked::Iterator(walk) => Some(walk),
            _ => None,
        }
    }

    fn required_loop(&mut self, iterator: IterId) -> Result<&mut IteratorLoop, NativeError> {
        self.iterator_loop(iterator)
            .ok_or_else(|| internal_error!("missing iterator loop"))
    }

    /// The running instruction runs again once this step is over.
    pub(crate) fn repeat_instruction(&mut self) {
        if let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(frame.ip() - 1);
        }
    }
}
