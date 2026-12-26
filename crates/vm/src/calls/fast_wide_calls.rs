//! Calls whose arguments are not simply one per parameter, by position.
//!
//! ```php
//! log_all('a', 'b', 'c');              // function log_all(...$lines)
//! make($class, name: 'x');             // a named argument
//! $this->target->run(...$arguments);   // into a variadic, or with names
//! first(1, 2, 3);                      // function first($a), with two to spare
//! ```
//!
//! [`Machine::fill_window`] writes one argument per parameter. These calls
//! need three more things, which the loop does here, in the same prepared
//! window (`calls::prepared_call`):
//!
//! - an argument past the last parameter goes above the callee's registers,
//!   where [`crate::calls::call_view::ArgumentSlots`] has it. When the
//!   function starts, a variadic parameter's arguments move from there into
//!   its array, and surplus ones stay for `func_get_args()`;
//! - a named argument goes to the parameter of that name. A parameter left
//!   open takes its default in the function's own code, as always;
//! - an unpacked array does either, once per element.
//!
//! The VM still does what PHP reports or converts: a missing or unknown
//! parameter, one passed twice, a type to coerce, a reference, a name that
//! a variadic parameter collects. The step that finds one has changed
//! nothing, so the VM runs that instruction from its start.

use std::rc::Rc;

use phera_bytecode::{
    ArgumentLayout, CallbackArguments, Function, Instruction, NameId, Reg, TypeMask,
};
use phera_value::{ArrayKey, PhpArray, Value};
use smallvec::SmallVec;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::ArgumentFacts;
use crate::calls::prepared_call::{CallFlags, CallKind, PreparedCall, PreparedCallee};
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::fast::{duplicate, store, store_integer};

/// The function of a prepared call, and where its arguments go.
struct WideCallee<'a> {
    code: &'a CodeTable,
    function: FunctionIndex,
    body: &'a Function,
    masks: &'a [TypeMask],
    base: usize,
    /// The registers below the arguments past the last parameter.
    window: usize,
}

/// How a parameter takes a value.
#[derive(PartialEq, Eq)]
enum Fit {
    AsIs,
    /// An integer for a `float` parameter becomes that float.
    Widened,
    /// By reference, or a type the value does not have: the VM's.
    Refused,
}

impl<'a> WideCallee<'a> {
    fn of(code: &'a CodeTable, function: FunctionIndex, base: usize) -> Self {
        Self {
            code,
            function,
            body: code.function(function),
            masks: code.parameter_masks(function),
            base,
            window: super::pending::php_window(code, function),
        }
    }

    fn is_variadic(&self) -> bool {
        self.body.argument_layout == ArgumentLayout::Variadic
    }

    /// How many parameters take one argument each.
    fn fixed(&self) -> usize {
        self.body.parameters.len() - usize::from(self.is_variadic())
    }

    /// The register of argument `index`.
    #[inline]
    fn slot(&self, index: usize) -> usize {
        match index.checked_sub(self.body.parameters.len()) {
            None => self.base + index,
            Some(past) => self.base + self.window + past,
        }
    }

    /// The parameter that a `NameArgument` of `caller` names, not counting a
    /// variadic one. Both files have the number of their names, so no text
    /// is read.
    #[inline]
    fn position_named(&self, caller: FunctionIndex, name: NameId) -> Option<usize> {
        let key = self.code.unit_prop_key(caller, name);
        self.body.parameters[..self.fixed()]
            .iter()
            .position(|parameter| self.code.unit_prop_key(self.function, parameter.name) == key)
    }

    /// The parameter called `name`, not counting a variadic one.
    fn position_of(&self, name: &[u8]) -> Option<usize> {
        let names = &self.code.unit(self.function).names;
        self.body.parameters[..self.fixed()]
            .iter()
            .position(|parameter| names[parameter.name.index()].as_bytes() == name)
    }
}

impl Machine<'_> {
    /// Runs the sends of the innermost prepared call from the instruction at
    /// `position` on, with the loads between them, as far as they go, and
    /// its `Call` when `enter` allows that (see [`Self::continue_call`]).
    /// [`Step::Slow`] when the first instruction is not one for here, with
    /// nothing changed.
    #[inline(never)]
    pub(super) fn continue_wide<const GUARDED: bool>(
        &mut self,
        position: Position,
        enter: bool,
    ) -> Step {
        let Some((function, call)) = self.wide_php_call() else {
            return Step::Slow;
        };
        self.fill_wide::<GUARDED>(position, enter, (call, function), true)
    }

    /// [`Self::continue_wide`] of `call`, a call of the PHP function
    /// `function`. `recorded` says whether the stack of prepared calls holds
    /// it already. If not, it is put there only when something stops the
    /// sends after the first; [`Step::Slow`] has not put it there.
    #[inline(never)]
    pub(super) fn fill_wide<const GUARDED: bool>(
        &mut self,
        position: Position,
        enter: bool,
        (mut call, function): (PreparedCall, FunctionIndex),
        recorded: bool,
    ) -> Step {
        let table = self.code;
        let caller = position.frame.function;
        let code = table.instructions(caller);
        let callee = WideCallee::of(table, function, call.base());
        let mut ip = position.ip;
        while let Some(instruction) = code.get(ip) {
            let after = |count: usize| Position {
                ip: ip + count,
                ..position
            };
            match *instruction {
                Instruction::SendLocal { .. }
                | Instruction::SendValue { .. }
                | Instruction::SendTake { .. }
                | Instruction::SendConst { .. }
                | Instruction::SendPath { .. }
                | Instruction::SendUserCallback {
                    arguments: CallbackArguments::Positional,
                    ..
                } => {
                    let index = call.sent as usize;
                    if !self.send_wide(after(1), instruction, (&callee, index)) {
                        break;
                    }
                    call.mark_sent(index, true);
                    ip += 1;
                }
                // Always directly before the send it is for.
                Instruction::NameArgument { name } => {
                    let Some(index) = callee.position_named(caller, name) else {
                        break;
                    };
                    let Some(send) = code.get(ip + 1) else {
                        break;
                    };
                    if self.is_filled(&callee, index)
                        || !self.send_wide(after(2), send, (&callee, index))
                    {
                        break;
                    }
                    call.mark_sent(index, true);
                    call.flags.insert(CallFlags::NAMED);
                    ip += 2;
                }
                Instruction::SendSpread { src }
                | Instruction::SendUserCallback {
                    src,
                    arguments: CallbackArguments::Array,
                } => {
                    let source = position.frame.base() + src.index();
                    if enter
                        && let Some(Instruction::Call { dst, .. }) = code.get(ip + 1)
                        && let Some(list) = self.spread_whole(source, &callee, &call)
                    {
                        let call = (call, function, recorded);
                        let entered = self.enter_with::<GUARDED>(after(2), *dst, call, Some(list));
                        if !matches!(entered, Step::Slow) {
                            return entered;
                        }
                    }
                    if !self.spread_wide(source, &callee, &mut call) {
                        break;
                    }
                    ip += 1;
                }
                Instruction::Call { dst, .. } if enter => {
                    let entering = (call, function, recorded);
                    match self.enter_with::<GUARDED>(after(1), dst, entering, None) {
                        Step::Slow => break,
                        step => return step,
                    }
                }
                // What it overwrites may have a destructor in the other loop.
                _ if GUARDED => break,
                Instruction::Clear { reg } => {
                    drop(
                        self.registers
                            .take_defined(position.frame.base() + reg.index()),
                    );
                    ip += 1;
                }
                Instruction::LoadInt { dst, value } => {
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    store_integer::<false, _>(slots, dst, i64::from(value));
                    ip += 1;
                }
                _ => {
                    let Some((dst, value)) = self.operand(after(1), instruction) else {
                        break;
                    };
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    store::<false, _>(slots, dst, value);
                    ip += 1;
                }
            }
        }
        if ip == position.ip {
            return Step::Slow;
        }
        if !recorded {
            self.stack.push_call(call, None);
        } else if let Some(record) = self.stack.last_call_mut() {
            *record = call;
        }
        Step::Done(ip)
    }

    /// The innermost prepared call, when it is to a PHP function, every
    /// argument so far passed its check, and no name waits or was collected
    /// by a variadic parameter.
    fn wide_php_call(&self) -> Option<(FunctionIndex, PreparedCall)> {
        let call = self.stack.last_call()?;
        match call.callee {
            PreparedCallee::Php(function)
                if call.flags == CallFlags::default() || call.flags == CallFlags::NAMED =>
            {
                Some((function, *call))
            }
            _ => None,
        }
    }

    fn is_filled(&self, callee: &WideCallee<'_>, index: usize) -> bool {
        self.registers
            .stored_at(callee.slot(index))
            .is_some_and(Option::is_some)
    }

    /// Whether, and how, argument `index` can be `value`.
    #[inline(always)]
    fn wide_fit(&self, callee: &WideCallee<'_>, index: usize, value: &Value) -> Fit {
        let parameters = &callee.body.parameters;
        let receiving = match index < parameters.len() {
            true => index,
            false if callee.is_variadic() => parameters.len() - 1,
            // `func_get_args()` alone sees it.
            false => return Fit::AsIs,
        };
        let parameter = &parameters[receiving];
        if parameter.by_reference {
            return Fit::Refused;
        }
        let Some(declared) = parameter.ty else {
            return Fit::AsIs;
        };
        let mask = callee.masks[receiving];
        if mask.intersects(crate::types::own_type(value)) {
            return Fit::AsIs;
        }
        match value {
            Value::Object(_) if self.accepts_declared_object(callee.function, declared, value) => {
                Fit::AsIs
            }
            Value::Int(_) if mask.intersects(TypeMask::FLOAT) => Fit::Widened,
            _ => Fit::Refused,
        }
    }

    /// Writes `value`, which fits as `fit` says, as argument `index`.
    #[inline(always)]
    fn put_wide(&mut self, callee: &WideCallee<'_>, index: usize, value: Value, fit: &Fit) {
        let value = match (fit, value) {
            (Fit::Widened, Value::Int(integer)) => Value::Float(integer as f64),
            (_, value) => value,
        };
        let slot = callee.slot(index);
        self.registers.grow_to(slot + 1);
        self.registers.put_empty(slot, value);
    }

    /// One send, to argument `index`, whose register is empty. `position` is
    /// after the instruction. `false`, with nothing changed, for the VM.
    fn send_wide(
        &mut self,
        position: Position,
        send: &Instruction,
        (callee, index): (&WideCallee<'_>, usize),
    ) -> bool {
        let caller_base = position.frame.base();
        let value = match *send {
            Instruction::SendLocal { local: source }
            | Instruction::SendValue { src: source, .. }
            | Instruction::SendUserCallback { src: source, .. } => {
                let operand = self.registers.slot_at(caller_base + source.index());
                let Some(Some(stored)) = operand.as_deref() else {
                    return false;
                };
                let Ok(value) = stored.try_deref() else {
                    return false;
                };
                duplicate(&value)
            }
            Instruction::SendTake { src, .. } => {
                let slot = caller_base + src.index();
                let Some(Some(stored)) = self.registers.stored_at(slot) else {
                    return false;
                };
                if stored.is_reference() {
                    return false;
                }
                let fit = self.wide_fit(callee, index, stored);
                if fit == Fit::Refused {
                    return false;
                }
                let value = self.registers.take(slot);
                self.put_wide(callee, index, value, &fit);
                return true;
            }
            Instruction::SendConst { constant } => {
                let constants = &self.code.cache(position.frame.function).constants;
                match constants.get(constant.index()) {
                    Some(literal) => literal.clone(),
                    None => return false,
                }
            }
            Instruction::SendPath { path } => match self.path_value(position, path) {
                Some(value) => value,
                None => return false,
            },
            _ => return false,
        };
        let fit = self.wide_fit(callee, index, &value);
        if fit == Fit::Refused {
            return false;
        }
        self.put_wide(callee, index, value, &fit);
        true
    }

    /// `...$array`: each element to the next argument, or for a string key
    /// to the parameter of that name. `false`, with nothing changed, for
    /// anything the VM has to report, convert or bind by reference.
    fn spread_wide(
        &mut self,
        source: usize,
        callee: &WideCallee<'_>,
        call: &mut PreparedCall,
    ) -> bool {
        let array = {
            let operand = self.registers.slot_at(source);
            let Some(Some(stored)) = operand.as_deref() else {
                return false;
            };
            match stored.try_deref().as_deref() {
                Ok(Value::Array(array)) => array.clone(),
                _ => return false,
            }
        };
        let first = call.sent as usize;
        // Names come first in no list, and a list's next registers are empty
        // unless names filled some.
        if call.flags == CallFlags::default()
            && let Some((_, elements)) = array.list_slots()
        {
            return self.spread_list(elements, callee, call);
        }
        let mut next = first;
        // The parameters filled by name, to empty them again.
        let mut named = SmallVec::<[usize; 8]>::new();
        for (key, value) in array.iter() {
            let index = match &key {
                // By position after a name of the same array is an error.
                ArrayKey::Int(_) => named.is_empty().then_some(next),
                ArrayKey::Interned(name) => callee.position_of(name.as_bytes()),
                ArrayKey::String(name) => callee.position_of(name.as_bytes()),
            }
            .filter(|&index| !self.is_filled(callee, index));
            let fitting = index
                .zip(value.try_deref().ok())
                .and_then(|(index, value)| {
                    let fit = self.wide_fit(callee, index, &value);
                    (fit != Fit::Refused).then(|| (index, duplicate(&value), fit))
                });
            let Some((index, value, fit)) = fitting else {
                for index in (first..next).chain(named) {
                    drop(self.registers.take_defined(callee.slot(index)));
                }
                return false;
            };
            self.put_wide(callee, index, value, &fit);
            match key {
                ArrayKey::Int(_) => next += 1,
                _ => named.push(index),
            }
        }
        if next > first {
            call.mark_sent(next - 1, true);
        }
        for index in named {
            call.mark_sent(index, true);
            call.flags.insert(CallFlags::NAMED);
        }
        true
    }

    /// [`Self::spread_wide`] of an array without string keys, after sends by
    /// position alone.
    fn spread_list(
        &mut self,
        elements: &[Option<Value>],
        callee: &WideCallee<'_>,
        call: &mut PreparedCall,
    ) -> bool {
        let first = call.sent as usize;
        let mut next = first;
        // Most lists fill parameters that take any value.
        let facts = self.code.facts(callee.function);
        if first + elements.len() <= callee.fixed()
            && facts.typed_parameters() == 0
            && facts.takes_values_only()
            && !elements
                .iter()
                .any(|element| matches!(element, None | Some(Value::Reference(_))))
        {
            self.registers.grow_to(callee.base + first + elements.len());
            for value in elements.iter().flatten() {
                self.registers
                    .put_empty(callee.base + next, duplicate(value));
                next += 1;
            }
            if next > first {
                call.mark_sent(next - 1, true);
            }
            return true;
        }
        for element in elements.iter().flatten() {
            let fitting = element.try_deref().ok().and_then(|value| {
                let fit = self.wide_fit(callee, next, &value);
                (fit != Fit::Refused).then(|| (duplicate(&value), fit))
            });
            let Some((value, fit)) = fitting else {
                for index in first..next {
                    drop(self.registers.take_defined(callee.slot(index)));
                }
                return false;
            };
            self.put_wide(callee, next, value, &fit);
            next += 1;
        }
        if next > first {
            call.mark_sent(next - 1, true);
        }
        true
    }

    /// `...$array` as the last argument of a call, when it is exactly the
    /// list that a variadic parameter without a type collects: the function
    /// gets the array itself, as a copy of it would be the same.
    ///
    /// ```php
    /// function __call($name, $arguments) { return $this->inner->$name(...$arguments); }
    /// ```
    fn spread_whole(
        &self,
        source: usize,
        callee: &WideCallee<'_>,
        call: &PreparedCall,
    ) -> Option<Rc<PhpArray>> {
        let last = callee.body.parameters.last()?;
        if !callee.is_variadic()
            || call.sent as usize != callee.fixed()
            || call.flags != CallFlags::default()
            || last.ty.is_some()
            || last.by_reference
        {
            return None;
        }
        let operand = self.registers.slot_at(source);
        let value = operand.as_deref()?.as_ref()?.try_deref().ok()?;
        let Value::Array(array) = &*value else {
            return None;
        };
        let (_, elements) = array.list_slots()?;
        // `current()` in the function starts at the first element.
        (array.key() == Some(ArrayKey::Int(0))
            && !elements
                .iter()
                .any(|element| matches!(element, None | Some(Value::Reference(_))))
            && Rc::ptr_eq(&array.values_list(), array))
        .then(|| array.clone())
    }

    /// `Call` of the innermost prepared call, which is `call`, to the PHP
    /// function `function`: `position` is after the instruction.
    /// [`Step::Slow`], with nothing changed, when an argument waits for a
    /// check or a parameter has neither argument nor default.
    #[inline(never)]
    pub(super) fn enter_wide(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
        function: FunctionIndex,
    ) -> Step {
        self.enter_with::<true>(position, destination, (call, function, true), None)
    }

    /// [`Self::enter_wide`] of a call that the stack of prepared calls holds
    /// if it is `recorded`. `whole` is what the variadic parameter gets when
    /// its arguments were not sent one by one ([`Self::spread_whole`]).
    fn enter_with<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (call, function, recorded): (PreparedCall, FunctionIndex, bool),
        whole: Option<Rc<PhpArray>>,
    ) -> Step {
        let facts = self.code.facts(function);
        let parameters = usize::from(facts.parameters);
        let sent = call.sent as usize + whole.as_ref().map_or(0, |list| list.len());
        let named = call.flags == CallFlags::NAMED;
        // More parameters than a frame can count the arguments of.
        if parameters > 64
            || !(named || call.flags == CallFlags::default())
            || sent < usize::from(facts.required)
            || self.stack.depth() >= self.frame_limit
        {
            return Step::Slow;
        }
        let callee = WideCallee::of(self.code, function, call.base());
        let fixed = callee.fixed();
        if named
            && callee.body.parameters[..fixed]
                .iter()
                .enumerate()
                .any(|(index, parameter)| !parameter.has_default && !self.is_filled(&callee, index))
        {
            return Step::Slow;
        }
        // No body without a frame reads the arguments that no parameter gets.
        let end = callee.slot(sent.saturating_sub(1)) + 1;
        if matches!(call.kind, CallKind::Function | CallKind::Method)
            && sent >= parameters.max(1)
            && facts.shape == FunctionShape::Plain
            && facts.takes_values_only()
            && self.may_skip_frame::<GUARDED>()
            && !(GUARDED && self.registers.frees_any(call.start(), end))
            && let Some(value) =
                self.entered_leaf(function, facts, (call.start(), call.base(), parameters))
        {
            if recorded {
                let _ = self.stack.pop_plain();
            }
            if GUARDED {
                self.registers
                    .release_frame(self.ids, call.start(), call.base());
            } else {
                self.registers.release_prepared(call.start(), end);
            }
            return self.finish_leaf::<GUARDED>(position, destination, value, function);
        }
        let variadic = callee.is_variadic().then(|| {
            if let Some(whole) = whole {
                return whole;
            }
            let count = sent.saturating_sub(fixed);
            if count == 0 {
                return PhpArray::empty_rc();
            }
            let values = (fixed..sent).map(|index| self.registers.take(callee.slot(index)));
            Rc::new(PhpArray::from_values(values, count))
        });
        let mut extra = sent.saturating_sub(parameters);
        if let Some(values) = &variadic {
            self.registers
                .put(callee.slot(fixed), Value::Array(values.clone()));
            self.registers.truncate(callee.base + callee.window);
            extra = 0;
        }
        if recorded {
            let _ = self.stack.pop_plain();
        }
        self.publish(position.ip);
        let mut frame = Frame::of_kind(function, call.kind, call.base(), Some(destination))
            .with_fast_return(call.kind != CallKind::Constructor && facts.is_fast_return());
        if sent < parameters {
            frame = frame.with_passed(sent);
        }
        self.stack.push(frame);
        if let Some(called) = call.called {
            self.stack.set_called(called);
        }
        // An empty list says no more than that nothing was passed for it.
        let original = variadic.filter(|values| !values.is_empty());
        if sent > parameters || original.is_some() {
            let extras = self.stack.current_extras_mut();
            if sent > parameters {
                extras.arguments = ArgumentFacts {
                    supplied: Some(sent),
                    count: Some(sent),
                    extra,
                };
            }
            extras.variadic = original;
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }
}
