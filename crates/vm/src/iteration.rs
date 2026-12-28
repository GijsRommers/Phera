//! Foreach snapshots and live reference traversal.

mod key_filter;

use phera_bytecode::{IterId, Reg, Target};
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, LiveRound, LiveWalk, Shared, Value};

use crate::calls::frame::{IteratorState, TraversalMode, Walked};
use crate::{AccessPath, Vm};

impl Vm {
    /// By-value foreach retains the array, so later writes separate by COW.
    pub(crate) fn iter_start(
        &mut self,
        iterator: IterId,
        source: Reg,
    ) -> Result<bool, NativeError> {
        let element = self.get(source);
        if matches!(&element, Value::Object(object) if object.lazy().is_some()) {
            return Ok(false);
        }
        self.iter_start_value(iterator, element)
    }

    pub(crate) fn iter_start_value(
        &mut self,
        iterator: IterId,
        element: Value,
    ) -> Result<bool, NativeError> {
        let state = match element {
            Value::Object(object) => {
                if object.class.is_traversable() {
                    return Ok(false);
                }
                if let Some(class) = self.hooked_property_class(&object) {
                    self.start_hooked_property_iteration(
                        iterator,
                        object,
                        class,
                        crate::access_mode::Binding::ByValue,
                    );
                    return Ok(true);
                }
                match self.object_walk(&object) {
                    Some(state) => state,
                    // The class supplies the properties itself.
                    None => IteratorState::over_array(Shared::new(self.visible_properties(
                        &object,
                        phera_extension_api::PropertyPurpose::Foreach,
                    )?)),
                }
            }
            Value::Array(array) => IteratorState::over_array(array),
            element => {
                self.warn_not_iterable(&element);
                IteratorState::over(Walked::Nothing)
            }
        };
        self.keep_iterator(iterator, state);
        Ok(true)
    }

    fn warn_not_iterable(&mut self, value: &Value) {
        self.warn(format!(
            "foreach() argument must be of type array|object, {} given",
            value.value_name()
        ));
    }

    /// By-reference foreach follows what `subject`, a reference, holds.
    pub(crate) fn iter_start_reference(
        &mut self,
        iterator: IterId,
        subject: Reg,
    ) -> Result<(), NativeError> {
        let value = self.read_place(
            &AccessPath::local(subject),
            crate::access_mode::Missing::Warn,
        )?;
        // Warned about here, once: the loop has no rounds.
        let iterable = value.is_array() || value.is_object();
        if !iterable {
            self.warn_not_iterable(&value);
        }
        let walked = match iterable {
            true => Walked::Reference {
                subject,
                walk: LiveWalk::start(),
            },
            false => Walked::Nothing,
        };
        self.keep_iterator(iterator, IteratorState::over(walked));
        Ok(())
    }

    /// Put a `foreach` state back among the running frame's loops.
    fn keep_iterator(&mut self, iterator: IterId, state: IteratorState) {
        self.call_stack
            .current_iterators_mut()
            .insert(iterator.0, state);
    }

    /// Ends those of the innermost frame's loops in `iterators` that go by
    /// reference, while the registers still hold what they walk.
    pub(crate) fn end_reference_loops(&mut self, iterators: impl Iterator<Item = IterId>) {
        for iterator in iterators {
            let Some(state) = self
                .call_stack
                .current_iterators_present()
                .and_then(|running| running.get_mut(iterator.0))
            else {
                continue;
            };
            let Walked::Reference { subject, .. } = state.walked else {
                continue;
            };
            if let Walked::Reference { walk, .. } =
                std::mem::replace(&mut state.walked, Walked::Nothing)
            {
                end_walk(walk, &self.raw_local(subject));
            }
        }
    }

    /// The body of the loop by reference that just started can copy the array.
    #[cold]
    pub(crate) fn expect_copies(&mut self, iterator: IterId) {
        if let Some(IteratorState {
            walked: Walked::Reference { walk, .. },
            ..
        }) = self.call_stack.current_iterators_mut().get_mut(iterator.0)
        {
            walk.copied();
        }
    }

    /// Advance in insertion order and bind a live element cell for reference iteration.
    pub(crate) fn iter_next<const TRACK_GENERATORS: bool>(
        &mut self,
        iterator: IterId,
        key: Option<Reg>,
        value: Reg,
        end: Target,
    ) -> Result<bool, NativeError> {
        if TRACK_GENERATORS && self.next_generator_element(iterator, key, value)? {
            return Ok(true);
        }
        let mut state = self
            .call_stack
            .current_iterators_mut()
            .remove(&iterator.0)
            .ok_or_else(|| internal_error!("missing iterator"))?;
        let subject = match state.walked {
            Walked::Traversal { .. } | Walked::Iterator(_) | Walked::Hooks(_) => {
                self.keep_iterator(iterator, state);
                return Ok(false);
            }
            Walked::Object { .. } => {
                self.next_object_value(&mut state, key, value, end)?;
                self.keep_iterator(iterator, state);
                return Ok(true);
            }
            Walked::Array { .. } | Walked::Nothing => {
                self.next_snapshot(&mut state, key, value, end)?;
                self.keep_iterator(iterator, state);
                return Ok(true);
            }
            Walked::Reference { subject, .. } => subject,
        };
        if let Some(entry) = self.next_live_element(&state, subject) {
            match entry {
                Some((element_key, element)) => {
                    if let Some(key) = key {
                        self.set_iteration_target(key, element_key.into())?;
                    }
                    self.set_iteration_target(value, element)?;
                }
                None => {
                    self.release_iterator_subject(&mut state)?;
                    self.jump(end)?;
                }
            }
            self.keep_iterator(iterator, state);
            return Ok(true);
        }
        match self.read_place(
            &AccessPath::local(subject),
            crate::access_mode::Missing::Silent,
        )? {
            Value::Object(object) => {
                self.next_object_reference(&mut state, &object, key, value, end)?;
            }
            Value::Array(_) => return Err(internal_error!("the array of a foreach is in use")),
            value => {
                self.warn_not_iterable(&value);
                self.release_iterator_subject(&mut state)?;
                self.jump(end)?;
            }
        }
        self.keep_iterator(iterator, state);
        Ok(true)
    }

    /// The next element of the array that a loop by reference walks, and a
    /// reference to it, `Some(None)` after the last one, `None` when
    /// `subject` does not refer to an array.
    fn next_live_element(
        &mut self,
        state: &IteratorState,
        subject: Reg,
    ) -> Option<Option<(ArrayKey, Value)>> {
        let Walked::Reference { walk, .. } = &state.walked else {
            return None;
        };
        let Value::Reference(cell) = self.raw_local(subject) else {
            return None;
        };
        let mut held = cell.try_borrow_mut().ok()?;
        let Value::Array(array) = &mut *held else {
            return None;
        };
        let round = match walk.next_element(array) {
            LiveRound::Shared => walk.next_in_copy(array),
            round => round,
        };
        Some(match round {
            LiveRound::Element(key, element) => Some((key, element)),
            LiveRound::End | LiveRound::Shared => None,
        })
    }

    /// Snapshot iteration borrows its owner directly, avoiding a new array owner on every element.
    #[inline]
    fn next_snapshot(
        &mut self,
        state: &mut IteratorState,
        key: Option<Reg>,
        destination: Reg,
        end: Target,
    ) -> Result<(), NativeError> {
        let entry = match &state.walked {
            Walked::Array { array, .. } => array.live_entry(state.next),
            _ => None,
        };
        let Some((position, element_key, element)) = entry else {
            state.next = IteratorState::END;
            return self.jump(end);
        };
        state.next = position + 1;
        // Bind first: the entry's borrow must end before a local destination
        // is assigned through a PHP reference.
        let element_key = Value::from(element_key);
        let element = element.deref().clone();
        // PHP writes the value, then the key: an old value the loop variable
        // held is released first.
        self.set_iteration_target(destination, element)?;
        if let Some(key) = key {
            self.set_iteration_target(key, element_key)?;
        }
        Ok(())
    }

    /// Write one iteration entry into its destination. A destination inside
    /// the locals prefix is a named variable, so it is assigned exactly as
    /// `Assign` does: a PHP reference in the slot is written through.
    pub(crate) fn set_iteration_target(
        &mut self,
        register: Reg,
        value: Value,
    ) -> Result<(), NativeError> {
        let locals = self
            .current()
            .map(|frame| frame.function().locals.len())
            .unwrap_or(usize::MAX);
        if register.index() >= locals {
            self.set(register, value);
            return Ok(());
        }
        self.assign_local(register, value)
    }
}

/// By-value, unkeyed iteration retains the current
/// register window and local IP. Live reference iteration uses iter_next instead.
///
/// The destination may be the loop's own variable (see the compiler's
/// foreach bindings). A variable that holds a PHP reference is written
/// through by the general handler, so the step leaves before the iterator
/// advances; any other old value is replaced, as `Assign` replaces it.
#[inline(always)]
pub(crate) fn snapshot_step(
    destination: Reg,
    end: Target,
    state: &mut IteratorState,
    slots: &mut crate::calls::registers::Tail<'_>,
    ip: &mut usize,
) -> bool {
    if holds_reference(slots, destination) {
        return false;
    }
    let Walked::Array { array, .. } = &state.walked else {
        return native_step(state, None, destination, slots);
    };
    match array.live_value(state.next) {
        Some((position, value)) => {
            state.next = position + 1;
            let value = element_value(value);
            put(slots, destination, value);
        }
        None => {
            state.next = IteratorState::END;
            *ip = end.index();
        }
    }
    true
}

/// `IterNextKeyed` of a by-value loop, as `Vm::iter_next` makes it: the
/// next entry of the array the loop iterates over (its value, then its
/// key, as PHP writes them), or the next of an object's own cursor; `false`
/// with nothing changed when the general handler must run, as for
/// [`snapshot_step`].
#[inline(never)]
pub(crate) fn keyed_step(
    (key, destination): (Reg, Reg),
    end: Target,
    state: &mut IteratorState,
    slots: &mut crate::calls::registers::Tail<'_>,
    ip: &mut usize,
) -> bool {
    if holds_reference(slots, destination) || holds_reference(slots, key) {
        return false;
    }
    let Walked::Array { array, .. } = &state.walked else {
        return native_step(state, Some(key), destination, slots);
    };
    match array.live_entry(state.next) {
        Some((position, element_key, value)) => {
            state.next = position + 1;
            let value = element_value(value);
            put(slots, destination, value);
            put(slots, key, element_key.into());
        }
        None => {
            state.next = IteratorState::END;
            *ip = end.index();
        }
    }
    true
}

/// [`keyed_step`] of a loop that walks no array: the next entry of an
/// object's own cursor.
#[inline(always)]
pub(crate) fn keyed_native_step(
    (key, destination): (Reg, Reg),
    state: &mut IteratorState,
    slots: &mut crate::calls::registers::Tail<'_>,
) -> bool {
    if holds_reference(slots, destination) || holds_reference(slots, key) {
        return false;
    }
    native_step(state, Some(key), destination, slots)
}

pub(crate) enum KeyedAddStep {
    /// Completed or made progress; advance by `spent` work units.
    Done(usize),
    /// Hit work budget mid-loop; yield to scheduler cleanly.
    Yield,
    /// Not applicable (e.g. first pass with missing keys) — run normal `keyed_step`.
    Fallback,
}

/// A bulk keyed add is a few machine instructions per entry, against a
/// full loop round on the general path: a bulk run gets this many entries
/// per step of the caller's budget, and is charged for them at that rate.
pub(crate) const BULK_ADDS_PER_WORK: usize = 4;

/// Bulk keyed-foreach accumulate fast path for:
/// `foreach ($src as $k => $v) { $dst[$k] += $v; }`.
#[inline(never)]
pub(crate) fn keyed_add_loop_step(
    (key, value): (Reg, Reg),
    end: Target,
    (func, iter_next_ip): (&phera_bytecode::Function, usize),
    state: &mut IteratorState,
    slots: &mut crate::calls::registers::Tail<'_>,
    ip: &mut usize,
    budget: usize,
) -> KeyedAddStep {
    let Some((dst_arr, expr_dst, clear_expr_dst)) =
        crate::calls::execution_loop::match_keyed_add_loop_fn(func, iter_next_ip, key, value)
    else {
        return KeyedAddStep::Fallback;
    };
    if dst_arr == key
        || dst_arr == value
        || dst_arr == expr_dst
        || holds_reference(slots, key)
        || holds_reference(slots, value)
        || holds_reference(slots, expr_dst)
    {
        return KeyedAddStep::Fallback;
    }
    let from = state.next;
    let Walked::Array { array, bulk_resume } = &mut state.walked else {
        return KeyedAddStep::Fallback;
    };
    // A fresh loop starts at the first entry, and one that a bulk run left
    // at its budget goes on after the entry it stood on, whose body has run.
    // Any other started loop stays on the general path, which already met
    // an entry the bulk run cannot add.
    if from != 0 && !std::mem::take(bulk_resume) {
        return KeyedAddStep::Fallback;
    }
    let src_rc = array.clone();
    let Some(Some(Value::Array(dst_rc))) = slots.get_mut(dst_arr.index()) else {
        return KeyedAddStep::Fallback;
    };
    let outcome = Shared::make_mut(dst_rc).add_matching_map_entries_from(
        &src_rc,
        from,
        budget.max(1).saturating_mul(BULK_ADDS_PER_WORK),
    );
    let write_last =
        |slots: &mut crate::calls::registers::Tail<'_>, last_pos: usize, last_sum: i64| {
            if let Some((element_key, val)) = src_rc.entry_at(last_pos) {
                let element_key = Value::from(element_key);
                let val = crate::fast::duplicate(&val.deref());
                put(slots, value, val);
                put(slots, key, element_key);
            }
            if clear_expr_dst {
                slots.clear::<false>(expr_dst);
            } else {
                put(slots, expr_dst, Value::Int(last_sum));
            }
        };
    match outcome {
        phera_value::MapAddOutcome::Done { last, count } => {
            if let Some((last_pos, last_sum)) = last {
                write_last(slots, last_pos, last_sum);
            }
            state.next = IteratorState::END;
            *ip = end.index();
            KeyedAddStep::Done(count)
        }
        phera_value::MapAddOutcome::Partial {
            last: Some((last_pos, last_sum)),
            count,
            yielded,
        } => {
            write_last(slots, last_pos, last_sum);
            state.next = last_pos + 1;
            *bulk_resume = yielded;
            *ip = iter_next_ip;
            if yielded {
                KeyedAddStep::Yield
            } else {
                KeyedAddStep::Done(count)
            }
        }
        phera_value::MapAddOutcome::Partial { last: None, .. } => KeyedAddStep::Fallback,
    }
}

/// Consume a combined entry from a by-value cursor on the ordinary path:
/// the value, then the key.
#[inline(never)]
fn native_step(
    state: &mut IteratorState,
    key: Option<Reg>,
    destination: Reg,
    slots: &mut crate::calls::registers::Tail<'_>,
) -> bool {
    let Walked::Traversal {
        cursor,
        mode: TraversalMode::Value,
    } = &mut state.walked
    else {
        return false;
    };
    let entry = if state.next == 0 {
        cursor.next_entry(key.is_some())
    } else {
        cursor.advance_entry(key.is_some(), 0)
    };
    let Some((value, index)) = entry else {
        return false;
    };
    state.next = 1;
    put(slots, destination, owned_value(value));
    if let Some((key, index)) = key.zip(index) {
        put(slots, key, owned_value(index));
    }
    true
}

/// Whether `register` holds a PHP reference, which an iteration entry is
/// written through rather than replacing it.
#[inline(always)]
fn holds_reference(slots: &crate::calls::registers::Tail<'_>, register: Reg) -> bool {
    matches!(
        slots.get(register.index()).as_deref(),
        Some(Some(Value::Reference(_)))
    )
}

/// Store one iteration entry over whatever the register held.
#[inline(always)]
fn put(slots: &mut crate::calls::registers::Tail<'_>, register: Reg, value: Value) {
    slots.store::<false>(register, value);
}

/// The value a by-value round gets from an element.
#[inline(always)]
pub(crate) fn element_value(element: &Value) -> Value {
    match element {
        Value::Reference(cell) => crate::fast::duplicate(&cell.borrow()),
        element => crate::fast::duplicate(element),
    }
}

/// Ends a loop by reference over the array that `subject` refers to.
#[inline]
pub(crate) fn end_walk(walk: LiveWalk, subject: &Value) {
    if let Value::Reference(cell) = subject
        && let Ok(mut held) = cell.try_borrow_mut()
        && let Value::Array(array) = &mut *held
    {
        walk.end(array);
    }
}

#[inline(always)]
pub(crate) fn owned_value(value: Value) -> Value {
    if value.is_reference() {
        value.deref().clone()
    } else {
        value
    }
}

impl Vm {
    /// Exhaustion and break must release the iterator's scratch alias to its subject.
    pub(crate) fn release_iterator_subject(
        &mut self,
        state: &mut IteratorState,
    ) -> Result<(), NativeError> {
        if let Walked::Reference { subject, .. } = state.walked {
            if let Walked::Reference { walk, .. } =
                std::mem::replace(&mut state.walked, Walked::Nothing)
            {
                end_walk(walk, &self.raw_local(subject));
            }
            self.clear_local(subject)?;
        }
        Ok(())
    }
}
