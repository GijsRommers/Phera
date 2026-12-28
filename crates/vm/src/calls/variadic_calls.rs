//! Calls of a function whose last parameter is variadic.
//!
//! ```php
//! function log_all(string $level, ...$lines) { ... }
//!
//! log_all('info', $a, $b);
//! log_all('info', ...$lines);
//! log_all('info');
//! ```
//!
//! The parameters before the variadic one take their arguments as those of
//! any function do ([`Machine::run_sends`]). What follows goes straight into
//! the array that the variadic parameter gets, and the frame starts: no
//! argument has a register of its own in between, and no call is recorded.
//!
//! An unpacked list that is all of it becomes that array itself, as a copy
//! would be the same.
//!
//! The first instruction that is anything else (another call among the
//! arguments, a type to convert) stops this as it stops any other call
//! (`calls::direct_entry`), and the arguments collected so
//! far go where a prepared call has them (`calls::fast_wide_calls`).

use phera_value::Shared;

use phera_bytecode::{CallbackArguments, Instruction, Reg, TypeId, TypeMask};
use phera_value::{ArrayKey, PhpArray, Value};
use smallvec::SmallVec;

use crate::calls::direct_entry::Sent;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::ArgumentFacts;
use crate::calls::prepared_call::{CallKind, PreparedCall};
use crate::code_table::FunctionIndex;
use crate::fast::{ScalarStep, duplicate, store, store_integer};
use crate::types::own_type;

impl Machine<'_> {
    /// [`Machine::fill_window`] for a function that does not take one
    /// argument per parameter. `call` has nothing but arguments by position
    /// that passed their checks.
    #[inline(never)]
    pub(super) fn fill_variadic<const GUARDED: bool>(
        &mut self,
        mut position: Position,
        function: FunctionIndex,
        mut call: PreparedCall,
        recorded: bool,
    ) -> Step {
        let facts = self.code.facts(function);
        let parameters = &self.code.function(function).parameters;
        let Some((last, before)) = parameters.split_last() else {
            return self.stop_filling::<GUARDED>(position, call, recorded);
        };
        if !last.variadic || last.by_reference || parameters.len() > 64 {
            return self.stop_filling::<GUARDED>(position, call, recorded);
        }
        let fixed = before.len();
        let base = call.base();
        let mut sent = call.sent as usize;
        if sent <= fixed {
            let Sent {
                ip,
                count,
                destination,
            } = self.run_sends::<GUARDED>(position, function, facts, (base, sent));
            if let Some(destination) = destination {
                position.ip = ip + 1;
                let entering = (call, function, recorded);
                let empty = Some(PhpArray::empty_rc());
                return self.start_wide(position, destination, entering, count, empty);
            }
            position.ip = ip;
            sent = count;
            if sent > 0 {
                call.mark_sent(sent - 1, true);
            }
            if sent < fixed || !self.no_destructor_waits::<GUARDED>() {
                return self.stop_filling::<GUARDED>(position, call, recorded);
            }
        }
        let declared = last
            .ty
            .map(|id| (id, self.code.parameter_masks(function)[fixed]));
        // Where a prepared call has the arguments from `fixed` on: the first
        // in the parameter's own register, the others past the window.
        let past = base + super::pending::window_of(facts);
        let slot = |offset: usize| match offset {
            0 => base + fixed,
            _ => past + offset - 1,
        };
        // This vector becomes the packed array's backing storage.
        let mut values: Vec<Option<Value>> = (0..sent - fixed)
            .map(|offset| self.registers.take_defined(slot(offset)))
            .collect();
        let table = self.code;
        let caller = position.frame.function;
        let caller_base = position.frame.base();
        let code = table.instructions(caller);
        let mut ip = position.ip;
        while let Some(instruction) = code.get(ip) {
            let after = |count: usize| Position {
                ip: ip + count,
                ..position
            };
            let value = match *instruction {
                Instruction::SendLocal { local: src }
                | Instruction::SendValue { src, .. }
                | Instruction::SendUserCallback {
                    src,
                    arguments: CallbackArguments::Positional,
                } => {
                    let operand = self.registers.slot_at(caller_base + src.index());
                    let Some(Some(stored)) = operand.as_deref() else {
                        break;
                    };
                    let Ok(value) = stored.try_deref() else {
                        break;
                    };
                    duplicate(&value)
                }
                Instruction::SendTake { src, .. } => {
                    let place = caller_base + src.index();
                    match self.registers.stored_at(place) {
                        Some(Some(stored))
                            if !stored.is_reference()
                                && self.variadic_fits(function, declared, stored) => {}
                        _ => break,
                    }
                    values.push(self.registers.take_defined(place));
                    ip += 1;
                    continue;
                }
                Instruction::SendConst { constant } => {
                    match table.cache(caller).constants.get(constant.index()) {
                        Some(literal) => literal.clone(),
                        None => break,
                    }
                }
                Instruction::SendPath { path } => match self.path_value(after(1), path) {
                    Some(value) => value,
                    None => break,
                },
                Instruction::SendSpread { src }
                | Instruction::SendUserCallback {
                    src,
                    arguments: CallbackArguments::Array,
                } => {
                    let source = caller_base + src.index();
                    let list = match declared {
                        None => self.plain_list(source),
                        Some(_) => self.list_fitting(source, |value| {
                            self.variadic_fits(function, declared, value)
                        }),
                    };
                    let Some(list) = list else {
                        break;
                    };
                    if values.is_empty()
                        && self.stack.depth() < self.frame_limit
                        && let Some(&Instruction::Call { dst, .. }) = code.get(ip + 1)
                        && collects_whole(&list)
                    {
                        let sent = fixed + list.len();
                        let entering = (call, function, recorded);
                        return self.start_wide(after(2), dst, entering, sent, Some(list));
                    }
                    if let Some((_, elements)) = list.list_slots() {
                        let elements = elements.iter().flatten();
                        values.extend(elements.map(|value| Some(duplicate(value))));
                    }
                    ip += 1;
                    continue;
                }
                Instruction::NameArgument { .. } if self.stack.depth() < self.frame_limit => {
                    if let Some(step) = self.start_named_variadic(
                        after(0),
                        (call, function, recorded),
                        fixed,
                        declared,
                        &mut values,
                    ) {
                        return step;
                    }
                    break;
                }
                Instruction::Call { dst, .. } if self.stack.depth() < self.frame_limit => {
                    let sent = fixed + values.len();
                    let list = match values.is_empty() {
                        true => PhpArray::empty_rc(),
                        false => Shared::new(PhpArray::from_list_slots(values)),
                    };
                    let entering = (call, function, recorded);
                    return self.start_wide(after(1), dst, entering, sent, Some(list));
                }
                Instruction::Clear { reg } => {
                    drop(self.registers.take_defined(caller_base + reg.index()));
                    ip += 1;
                    if !self.no_destructor_waits::<GUARDED>() {
                        break;
                    }
                    continue;
                }
                Instruction::LoadInt { dst, value } => {
                    let slots = &mut self.registers.tail_mut(caller_base);
                    let stored = store_integer::<GUARDED, _>(slots, dst, i64::from(value));
                    ip += 1;
                    if stored == ScalarStep::Released && !self.no_destructor_waits::<GUARDED>() {
                        break;
                    }
                    continue;
                }
                _ => {
                    let Some((dst, value)) = self.operand(after(1), instruction) else {
                        break;
                    };
                    let slots = &mut self.registers.tail_mut(caller_base);
                    let stored = store::<GUARDED, _>(slots, dst, value);
                    ip += 1;
                    if stored == ScalarStep::Released && !self.no_destructor_waits::<GUARDED>() {
                        break;
                    }
                    continue;
                }
            };
            if !self.variadic_fits(function, declared, &value) {
                break;
            }
            values.push(Some(value));
            ip += 1;
        }
        let count = values.len();
        if count > 0 {
            self.registers.grow_to(slot(count - 1) + 1);
            for (offset, value) in values.into_iter().flatten().enumerate() {
                self.registers.put_empty(slot(offset), value);
            }
            call.mark_sent(fixed + count - 1, true);
        }
        position.ip = ip;
        self.stop_filling::<GUARDED>(position, call, recorded)
    }

    /// Only exact fits can be copied as-is. Conversions, including integer
    /// widening, stay with the ordinary binder.
    #[inline]
    fn variadic_fits(
        &self,
        function: FunctionIndex,
        declared: Option<(TypeId, TypeMask)>,
        value: &Value,
    ) -> bool {
        declared.is_none_or(|(id, mask)| {
            mask.intersects(own_type(value))
                || value.is_object() && self.accepts_declared_object(function, id, value)
        })
    }

    /// Read a trailing group of named arguments without consuming a send.
    /// Stop at anything that may require a diagnostic or user code. The
    /// caller resumes at the first NameArgument on failure.
    #[inline(never)]
    fn start_named_variadic(
        &mut self,
        position: Position,
        entering: (PreparedCall, FunctionIndex, bool),
        fixed: usize,
        declared: Option<(TypeId, TypeMask)>,
        values: &mut Vec<Option<Value>>,
    ) -> Option<Step> {
        let function = entering.1;
        let caller = position.frame.function;
        let code = self.code.instructions(caller);
        let mut ip = position.ip;
        let mut named = NamedValues::new();
        while let Some(&Instruction::NameArgument { name }) = code.get(ip) {
            if named.len() == named.inline_size() {
                return None;
            }
            let key = self.code.unit_prop_key(caller, name);
            if self.code.function(function).parameters[..fixed]
                .iter()
                .any(|parameter| self.code.unit_prop_key(function, parameter.name) == key)
                || named
                    .iter()
                    .any(|(prior, _)| self.code.unit_prop_key(caller, *prior) == key)
            {
                return None;
            }
            let value = match *code.get(ip + 1)? {
                Instruction::SendLocal { local: src } | Instruction::SendValue { src, .. } => {
                    let value = self
                        .registers
                        .value_at(position.frame.base() + src.index())?;
                    duplicate(&*value.try_deref().ok()?)
                }
                Instruction::SendConst { constant } => self
                    .code
                    .cache(caller)
                    .constants
                    .get(constant.index())?
                    .clone(),
                _ => return None,
            };
            if !self.variadic_fits(function, declared, &value) {
                return None;
            }
            named.push((name, value));
            ip += 2;
        }
        let &Instruction::Call { dst, .. } = code.get(ip)? else {
            return None;
        };
        let positional = fixed + values.len();
        let sent = positional + named.len();
        let mut list = PhpArray::with_capacity_for(sent - fixed, true);
        for (i, value) in values.drain(..).flatten().enumerate() {
            list.insert(ArrayKey::Int(i as i64), value);
        }
        let names = &self.code.cache(caller).names;
        for (name, value) in named {
            list.insert(names[name.index()].key.clone(), value);
        }
        let step = self.start_wide(
            Position {
                ip: ip + 1,
                ..position
            },
            dst,
            entering,
            sent,
            Some(Shared::new(list)),
        );
        // The trace includes named extras. func_num_args() and
        // func_get_args() see only the positional prefix.
        self.stack.current_extras_mut().arguments = ArgumentFacts {
            supplied: Some(sent),
            count: Some(positional),
        };
        Some(step)
    }

    /// The array in register `source`, when each of its elements can be an
    /// argument by position as it is: none has a name or is a reference.
    pub(super) fn plain_list(&self, source: usize) -> Option<Shared<PhpArray>> {
        self.list_fitting(source, |_| true)
    }

    pub(super) fn list_fitting(
        &self,
        source: usize,
        fits: impl Fn(&Value) -> bool,
    ) -> Option<Shared<PhpArray>> {
        let operand = self.registers.slot_at(source);
        let value = operand.as_deref()?.as_ref()?.try_deref().ok()?;
        let Value::Array(array) = &*value else {
            return None;
        };
        let (_, elements) = array.list_slots()?;
        elements
            .iter()
            .all(|element| match element {
                None | Some(Value::Reference(_)) => false,
                Some(value) => fits(value),
            })
            .then(|| array.clone())
    }

    /// Pushes the frame of `call`, a call of `function` that the stack of
    /// prepared calls holds if it is `recorded`, with `sent` arguments, which
    /// are in their registers. `collected` is what a variadic parameter gets.
    /// `position` is after the `Call`, whose result goes to `destination`.
    #[inline]
    pub(super) fn start_wide(
        &mut self,
        position: Position,
        destination: Reg,
        (call, function, recorded): (PreparedCall, FunctionIndex, bool),
        sent: usize,
        collected: Option<Shared<PhpArray>>,
    ) -> Step {
        let facts = self.code.facts(function);
        let parameters = usize::from(facts.parameters);
        let base = call.base();
        let surplus = sent.checked_sub(parameters);
        let mut frame = Frame::of_kind(function, call.kind, base, Some(destination))
            .with_fast_return(call.kind != CallKind::Constructor && facts.is_fast_return());
        match surplus {
            None => frame = frame.with_passed(sent),
            Some(0) if collected.is_none() => {}
            Some(surplus) if surplus <= Frame::MAX_SURPLUS => frame = frame.with_surplus(surplus),
            Some(_) => {}
        }
        if let Some(collected) = collected {
            let end = base + super::pending::window_of(facts);
            self.registers.truncate(end);
            // The register that no instruction names keeps the arguments as
            // they came. An empty list says no more than that nothing was
            // passed for it.
            if !collected.is_empty() {
                self.registers
                    .put_empty(end - 1, Value::Array(collected.clone()));
            }
            self.registers
                .put_empty(base + parameters - 1, Value::Array(collected));
        }
        if recorded {
            let _ = self.stack.pop_plain();
        }
        self.publish(position.ip);
        self.stack.push(frame);
        if let Some(called) = call.called {
            self.stack.set_called(called);
        }
        if surplus.is_some_and(|surplus| surplus > Frame::MAX_SURPLUS) {
            self.stack.current_extras_mut().arguments = ArgumentFacts {
                supplied: Some(sent),
                count: Some(sent),
            };
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }
}

type NamedValues = SmallVec<[(phera_bytecode::NameId, Value); 4]>;

/// Whether `list` is just what a variadic parameter makes of its elements:
/// `current()` in the function starts at the first one.
pub(super) fn collects_whole(list: &Shared<PhpArray>) -> bool {
    list.key() == Some(ArrayKey::Int(0))
        && Shared::ptr_eq(&phera_value::PhpArray::values_list(list), list)
}
