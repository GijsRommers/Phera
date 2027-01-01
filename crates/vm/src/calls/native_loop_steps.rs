//! What a native loop does between two callbacks: it takes what the last one
//! returned, moves on, and says what the next one is given.
//!
//! ```php
//! array_map(fn ($x) => $x * 2, [1, 2]);
//! // begin:       the callback gets 1
//! // advance(2):  2 goes into the result, the callback gets 2
//! // advance(4):  4 goes into the result, nothing is left
//! ```
//!
//! The same step serves the interpreter loop, which makes it as a callback
//! returns (`calls::native_loop_returns`), and the VM, which makes it when
//! the return or the next call needs more than that. So a step never enters
//! a callback, warns or throws itself.

use phera_value::Shared;
use std::cell::RefCell;

use phera_extension_api::{NativeError, RequestState};
use phera_value::{ArrayKey, NoDiagnostics, Value};

use crate::calls::native_loops::{FilterArguments, Kind, NativeLoop, Search};
use crate::calls::native_sorts::{NativeSort, SortStep};

/// The arguments of one callback: `array_walk` passes the most, three.
#[derive(Default)]
pub(crate) struct LoopArguments {
    values: [Value; 3],
    count: usize,
}

impl LoopArguments {
    pub(super) fn one(value: Value) -> Self {
        Self {
            values: [value, Value::Null, Value::Null],
            count: 1,
        }
    }

    pub(super) fn two(first: Value, second: Value) -> Self {
        Self {
            values: [first, second, Value::Null],
            count: 2,
        }
    }

    /// The first `count` of `values`.
    pub(crate) fn of(values: [Value; 3], count: usize) -> Self {
        Self { values, count }
    }

    pub(super) fn as_mut_slice(&mut self) -> &mut [Value] {
        &mut self.values[..self.count]
    }
}

/// What the interpreter loop hands to the VM about the innermost native
/// loop, when it does not go on with the next callback itself.
pub(crate) enum LoopTurn {
    /// The callback returned this, and the built-in has not seen it yet.
    Returned(Value),
    /// The comparison has an answer, but its warning handler runs first.
    ResumeSort,
    /// The next callback gets these.
    Call(LoopArguments),
    /// The built-in is done, and its state holds the result.
    Finished,
    /// The built-in itself throws this.
    Failed(NativeError),
}

impl From<Result<Option<LoopArguments>, NativeError>> for LoopTurn {
    /// What a step answered.
    fn from(step: Result<Option<LoopArguments>, NativeError>) -> Self {
        match step {
            Ok(Some(arguments)) => Self::Call(arguments),
            Ok(None) => Self::Finished,
            Err(error) => Self::Failed(error),
        }
    }
}

/// An `array_walk` in the middle of its callbacks. It walks the variable's
/// array as it is at that moment, by position, as PHP does: the callback may
/// change the array it walks.
pub(super) struct Walk {
    variable: Shared<RefCell<Value>>,
    /// `array_walk`'s own third argument, the callback's third.
    extra: Option<Value>,
    /// Whether the callback takes the element by reference.
    by_reference: bool,
    /// The slot of the element whose callback runs, or the next one to try.
    position: usize,
    /// The element while its callback runs. PHP makes every element it walks
    /// a reference, so that the callback may drop the array.
    element: Option<Shared<RefCell<Value>>>,
    /// Whether the walk made `element`, so that it turns back into a plain
    /// value unless the callback kept a handle on it.
    made: bool,
    /// The cell of an element that turned back, for the next one.
    spare: Option<Shared<RefCell<Value>>>,
    /// The address of the array when the callback was called, to see whether
    /// the callback gave the variable another one. Only ever compared.
    array: usize,
}

impl Walk {
    pub(super) fn new(
        variable: Shared<RefCell<Value>>,
        extra: Option<Value>,
        by_reference: bool,
    ) -> Self {
        Self {
            variable,
            extra,
            by_reference,
            position: 0,
            element: None,
            made: false,
            spare: None,
            array: 0,
        }
    }

    /// The callback's arguments for the next element, if there is one.
    fn arguments(&mut self) -> Result<Option<LoopArguments>, NativeError> {
        let Ok(mut variable) = self.variable.try_borrow_mut() else {
            return Err(internal_error!("array_walk variable"));
        };
        let Value::Array(array) = &mut *variable else {
            return Err(not_iterable());
        };
        let Some(position) = array.live_from(self.position) else {
            return Ok(None);
        };
        self.position = position;
        let array = Shared::make_mut(array);
        self.array = address(array);
        let Some((key, element)) = array.entry_at_mut(position) else {
            return Err(internal_error!("array_walk element"));
        };
        self.made = !element.is_reference();
        let cell = if let Value::Reference(cell) = element {
            phera_value::reference_taken(cell);
            cell.clone()
        } else {
            let value = std::mem::take(element);
            let cell = match self.spare.take() {
                Some(cell) => {
                    cell.replace(value);
                    cell
                }
                None => Shared::new(RefCell::new(value)),
            };
            *element = Value::Reference(cell.clone());
            cell
        };
        // An element may be the variable itself (`$a[] = &$a`).
        drop(variable);
        let value = if self.by_reference {
            Value::Reference(cell.clone())
        } else {
            match cell.try_borrow() {
                Ok(value) => value.clone(),
                Err(_) => return Err(internal_error!("array_walk element")),
            }
        };
        self.element = Some(cell);
        let count = 2 + usize::from(self.extra.is_some());
        Ok(Some(LoopArguments {
            values: [
                value,
                Value::from(key),
                self.extra.clone().unwrap_or_default(),
            ],
            count,
        }))
    }

    /// The callback for the element is over: the element is a plain value
    /// again if nothing else holds the reference, and the walk moves on.
    fn leave_element(&mut self, state: &mut RequestState) {
        let Some(cell) = self.element.take() else {
            return;
        };
        let sole = self.made && Shared::strong_count(&cell) == 2 && Shared::weak_count(&cell) == 0;
        let next = self.position + 1;
        let Ok(mut variable) = self.variable.try_borrow_mut() else {
            return;
        };
        let Value::Array(array) = &mut *variable else {
            return;
        };
        let holds = matches!(
            array.value_at(self.position),
            Some(Value::Reference(held)) if Shared::ptr_eq(held, &cell)
        );
        // Another array than the one walked starts at its own pointer. A
        // copy of that one, which has the same element, does not.
        self.position = match holds || address(array) == self.array {
            true => next,
            false => array.pointer_position(),
        };
        if sole
            && holds
            && let Some(array) = Shared::get_mut(array)
            && let Some((_, element)) = array.entry_at_mut(next - 1)
        {
            *element = cell.take();
            self.spare = Some(cell);
        } else if self.made && Shared::strong_count(&cell) > 2 {
            state.track_cycle_reference(&cell);
        }
    }
}

fn address(array: &phera_value::PhpArray) -> usize {
    std::ptr::from_ref(array) as usize
}

#[cold]
fn not_iterable() -> NativeError {
    NativeError::type_error("Iterated value is no longer an array or object")
}

/// By-value callbacks observe the current referent, while a kept entry
/// of array_filter retains the original reference in the result. Nothing
/// that the callback does to its parameter reaches the variable behind it.
#[inline]
pub(super) fn callback_value(element: &Value) -> Value {
    match element {
        Value::Reference(_) => element.deref().clone(),
        element => element.duplicate(),
    }
}

impl NativeLoop {
    /// Whether [`NativeLoop::advance`] can take `value` here: the innermost
    /// loop called the frame at `depth`, its step raises no warning, and it
    /// is not an extension's, whose steps need the whole VM.
    #[inline]
    pub(super) fn steps_quietly(&self, depth: usize, value: &Value) -> bool {
        self.depth == depth
            && match self.kind {
                Kind::Filter(_) | Kind::Search(_) => !is_nan(value),
                Kind::Stepped => self
                    .sort
                    .as_ref()
                    .is_some_and(|sort| sort.takes_quietly(value)),
                Kind::Map
                | Kind::Map2
                | Kind::Reduce
                | Kind::Walk
                | Kind::Forward
                | Kind::Construct => true,
                // The next autoloader needs the whole VM.
                Kind::Load => false,
            }
    }

    /// Whether a step over a value without handles drops nothing: a kind
    /// that [`NativeLoop::advance_into`] does without [`LoopArguments`].
    #[inline]
    pub(super) fn walks_one_array(&self) -> bool {
        matches!(
            self.kind,
            Kind::Map | Kind::Filter(_) | Kind::Reduce | Kind::Search(_)
        )
    }

    /// The same for every kind whose step releases nothing but `value`: a
    /// sort answers a comparison, and in the end replaces an array by one
    /// with the same elements.
    #[inline]
    pub(super) fn steps_without_release(&self) -> bool {
        self.walks_one_array() || self.sort.is_some()
    }

    /// [`NativeLoop::advance`], with the next arguments given to `place` by
    /// their index. `false` when the built-in is done.
    #[inline]
    pub(super) fn advance_into(
        &mut self,
        value: Value,
        state: &mut RequestState,
        mut place: impl FnMut(usize, Value),
    ) -> Result<bool, NativeError> {
        if !self.walks_one_array() {
            let Some(mut arguments) = self.advance(value, state)? else {
                return Ok(false);
            };
            for (index, argument) in arguments.as_mut_slice().iter_mut().enumerate() {
                place(index, std::mem::take(argument));
            }
            return Ok(true);
        }
        if !self.take_answer(value)? {
            return Ok(false);
        }
        let Some(start) = self.position.and_then(|pos| pos.checked_add(1)) else {
            return Ok(false);
        };
        // One cursor walk, including any holes. Only copy a key when the
        // callback receives it, and never read through a reference for
        // ARRAY_FILTER_USE_KEY.
        if matches!(
            self.kind,
            Kind::Filter(FilterArguments::Both | FilterArguments::Key) | Kind::Search(_)
        ) {
            let Some((position, key, element)) = self.input.live_entry(start) else {
                self.position = None;
                return Ok(false);
            };
            self.position = Some(position);
            if self.kind == Kind::Filter(FilterArguments::Key) {
                place(0, Value::from(key));
            } else {
                place(0, callback_value(element));
                place(1, Value::from(key));
            }
        } else {
            let Some((position, element)) = self.input.live_value(start) else {
                self.position = None;
                return Ok(false);
            };
            self.position = Some(position);
            let element = callback_value(element);
            if self.kind == Kind::Reduce {
                place(0, std::mem::take(&mut self.carry));
                place(1, element);
            } else {
                place(0, element);
            }
        }
        Ok(true)
    }

    /// Takes what the callback returned for the element at the position of
    /// a walk over one array. `false` when that decides the result.
    #[inline]
    fn take_answer(&mut self, value: Value) -> Result<bool, NativeError> {
        match self.kind {
            Kind::Map => {
                if let Some((key, _)) = self.element() {
                    self.result.insert(key, value);
                }
            }
            Kind::Filter(_) => {
                let keeps = match value {
                    Value::Boolean(flag) => flag.get(),
                    other => {
                        let keeps = phera_value::to_bool(&other);
                        crate::fast::release(other);
                        keeps
                    }
                };
                if keeps && let Some((key, element)) = self.element() {
                    let element = match element {
                        Value::Reference(_) => self.input.copy_element(element),
                        element => crate::fast::duplicate(element),
                    };
                    self.result.insert(key, element);
                }
            }
            Kind::Search(search) => {
                let answer = phera_value::to_bool(&value);
                crate::fast::release(value);
                if answer != (search == Search::All) {
                    self.carry = match (search, self.element()) {
                        (Search::Any, _) => Value::Bool(true),
                        (Search::All, _) => Value::Bool(false),
                        (Search::Key, Some((key, _))) => Value::from(key),
                        (Search::Value, Some((_, element))) => element.deref().clone(),
                        (_, None) => return Err(internal_error!("native loop element")),
                    };
                    return Ok(false);
                }
            }
            Kind::Reduce => self.carry = plain(value),
            _ => return Err(internal_error!("native loop kind")),
        }
        Ok(true)
    }

    /// Takes what the last callback returned and answers with the arguments
    /// of the next one, or `None` when the built-in is done.
    pub(super) fn advance(
        &mut self,
        value: Value,
        state: &mut RequestState,
    ) -> Result<Option<LoopArguments>, NativeError> {
        match self.kind {
            Kind::Map | Kind::Filter(_) | Kind::Search(_) | Kind::Reduce => {
                if !self.take_answer(value)? {
                    return Ok(None);
                }
            }
            Kind::Map2 => {
                self.result.push(value)?;
                if let Some((array, position)) = &mut self.second {
                    *position = position.and_then(|position| array.next_position(position));
                }
            }
            Kind::Forward => {
                self.carry = plain(value);
                return Ok(None);
            }
            // What a constructor returns is ignored.
            Kind::Construct => return Ok(None),
            Kind::Load => return Err(internal_error!("native loop kind")),
            Kind::Walk => {
                if let Some(walk) = &mut self.walk {
                    walk.leave_element(state);
                }
                return self.arguments();
            }
            Kind::Stepped => {
                let Some(sort) = &mut self.sort else {
                    return Err(internal_error!("native loop sort"));
                };
                let again = sort.answered(&value, &mut NoDiagnostics);
                return next_comparison(sort, again);
            }
        }
        self.position = self
            .position
            .and_then(|position| self.input.next_position(position));
        self.arguments()
    }

    /// The callback's arguments for the element at the state's position,
    /// or `None` past the last one.
    pub(super) fn arguments(&mut self) -> Result<Option<LoopArguments>, NativeError> {
        match self.kind {
            Kind::Walk => {
                return match &mut self.walk {
                    Some(walk) => walk.arguments(),
                    None => Err(internal_error!("array_walk state")),
                };
            }
            Kind::Stepped => {
                return match &mut self.sort {
                    Some(sort) => next_comparison(sort, None),
                    None => Err(internal_error!("native loop sort")),
                };
            }
            Kind::Forward | Kind::Construct | Kind::Load => {
                return Err(internal_error!("a call without elements"));
            }
            Kind::Map2 => {
                let second = self
                    .second
                    .as_ref()
                    .and_then(|(array, position)| array.value_at((*position)?));
                let first = self
                    .position
                    .and_then(|position| self.input.value_at(position));
                if first.is_none() && second.is_none() {
                    return Ok(None);
                }
                let value = |slot: Option<&Value>| {
                    slot.map(|value| value.deref().clone()).unwrap_or_default()
                };
                return Ok(Some(LoopArguments::two(value(first), value(second))));
            }
            _ => {}
        }
        let Some(element) = self
            .position
            .and_then(|position| self.input.value_at(position))
        else {
            return Ok(None);
        };
        Ok(Some(match self.kind {
            Kind::Filter(FilterArguments::Key) => LoopArguments::one(self.element_key()),
            Kind::Filter(FilterArguments::Both) | Kind::Search(_) => {
                LoopArguments::two(callback_value(element), self.element_key())
            }
            Kind::Reduce => {
                LoopArguments::two(std::mem::take(&mut self.carry), callback_value(element))
            }
            _ => LoopArguments::one(callback_value(element)),
        }))
    }

    /// The entry of the element whose callback runs.
    #[inline]
    fn element(&self) -> Option<(ArrayKey, &Value)> {
        self.input.entry_at(self.position?)
    }

    fn element_key(&self) -> Value {
        self.element()
            .map_or(Value::Null, |(key, _)| Value::from(key))
    }

    /// The value the built-in's call evaluates to, once it is done.
    pub(super) fn into_result(self) -> Value {
        match self.kind {
            Kind::Reduce | Kind::Forward | Kind::Construct | Kind::Search(_) | Kind::Load => {
                self.carry
            }
            Kind::Map | Kind::Map2 | Kind::Filter(_) => Value::Array(Shared::new(self.result)),
            Kind::Stepped | Kind::Walk => Value::Bool(true),
        }
    }

    /// The callback threw: what the built-in still does on the way out,
    /// apart from an extension's (`Vm::abandon_native_loop`).
    pub(super) fn abandon(&mut self, state: &mut RequestState) {
        if let Some(sort) = self.sort.take() {
            sort.abandon();
        }
        if let Some(walk) = &mut self.walk {
            walk.leave_element(state);
        }
        // PHP runs no destructor of an object whose constructor threw.
        if matches!(self.kind, Kind::Construct)
            && let Value::Object(object) = &self.carry
        {
            object.mark_destructed();
        }
    }
}

/// The arguments of a sort's next comparison: `again`, the pair it asks
/// about once more, or the next pair.
pub(super) fn next_comparison(
    sort: &mut NativeSort,
    again: Option<[Value; 2]>,
) -> Result<Option<LoopArguments>, NativeError> {
    let [left, right] = match again {
        Some(pair) => pair,
        None => match sort.next_step() {
            SortStep::Compare(pair) => pair,
            SortStep::Done(result) => return result.map(|()| None),
        },
    };
    Ok(Some(LoopArguments::two(left, right)))
}

/// What a callback's `return` by reference returned, as its value.
fn plain(value: Value) -> Value {
    match value {
        Value::Reference(_) => value.deref().clone(),
        value => value,
    }
}

pub(super) fn is_nan(value: &Value) -> bool {
    matches!(value, Value::Double(float) if float.get().is_nan())
}
