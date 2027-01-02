//! Literal-array membership and pure synchronous built-ins executed inside the
//! interpreter loop.
//!
//! ```php
//! if (in_array($role, ['admin', 'editor'], true)) { ... }
//! if (str_starts_with($path, '/api/')) { ... }
//! ```
//!
//! When a `CallNativeDirect` symbol has already linked to a [`PureNative`]
//! built-in and its arguments match the exact non-coercing types (with no
//! warnings, errors, or callbacks possible), the loop computes the result
//! directly without leaving `Machine::run`. Any edge case returns `None`
//! before mutating any register so the VM's general handler runs it with full
//! PHP semantics.

use phera_value::Flag;

use phera_bytecode::{ConstId, Instruction, Reg, SymbolId};
use phera_value::names::NameHash;
use phera_value::{NoDiagnostics, PhpArray, Value, power_of_two_digits};

use phera_extension_api::NativeFn;

use crate::calls::call_state::CallTarget;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::lean_natives::{LEAN_ARGUMENTS, Selected};
use crate::calls::prepared_call::{CallFlags, PreparedCall};
use crate::calls::sync_native::{LeanBody, PureNative, accepts_lean_window};
use crate::fast::{ScalarStep, store};

/// `str_replace` and `explode` on a longer text are left to their own
/// functions, whose search prepares itself and then compares many bytes at a
/// time. For a short text, one byte after another costs less.
const SHORT_TEXT: usize = 256;

const DEFAULT_TRIM_BYTES: &[u8] = b" \n\r\t\x0b\0";

#[inline(never)]
fn select_lean(
    registry: &phera_extension_api::Registry,
    id: phera_extension_api::NativeId,
    values: &[Option<Value>],
) -> Option<Selected> {
    match registry.sync_selector_at(id)? {
        phera_extension_api::Selector::Quiet(handler, _) => Some(Selected::Quiet(handler)),
        phera_extension_api::Selector::Lean(select) => {
            Some(Selected::Body(LeanBody::Window(select(values)?.window)))
        }
        phera_extension_api::Selector::Full(_) => None,
    }
}

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn finish_general_call(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
    ) -> Step {
        if call.flags.contains(CallFlags::DIRECT_NATIVE) {
            return self.finish_direct_method(position, destination, call);
        }
        if call.flags.contains(CallFlags::CLASS_QUERY)
            && let Some(step) = self.class_query_in_loop(position, destination, call)
        {
            return step;
        }
        // An async registration can select a lean implementation for
        // these actual arguments. Only ordinary caller binding can use
        // the current file's strict_types in the lean environment.
        if let Some(super::call_state::Callee {
            target: CallTarget::Native(id),
            argument_binding: super::callback_binding::ArgumentBinding::Caller,
            ..
        }) = self.stack.top_callee()
            && self.stack.top_named().is_none()
            && let Some(step) = self.lean_prepared(position, destination, call, *id)
        {
            return step;
        }
        if let Some(super::call_state::Callee {
            target: CallTarget::Method { method, .. },
            ..
        }) = self.stack.top_callee()
            && let crate::classes::MethodBody::Closure(operation) = method.body
        {
            return self.call_closure_method(position, destination, call, operation);
        }
        if let Some(step) = self.start_prepared_loop(position, destination, call) {
            return step;
        }
        let Some(result) = self.general_native_answer(call) else {
            return Step::Slow;
        };
        self.stack.pop_plain();
        self.registers.truncate(call.start());
        self.registers
            .put(position.frame.base() + destination.index(), result);
        if self.spend_work() {
            self.publish(position.ip);
            return Step::Yield;
        }
        Step::Done(position.ip)
    }

    fn general_native_answer(&self, call: PreparedCall) -> Option<Value> {
        if !call.is_plain() {
            return None;
        }
        if self
            .stack
            .top_named()
            .is_some_and(|named| !named.is_empty())
        {
            return None;
        }
        let count = call.sent as usize;
        let callee = self.stack.top_callee()?;
        self.registers
            .with_arguments(call.base(), count, |window| -> Option<Value> {
                match callee.target {
                    CallTarget::Intrinsic(crate::intrinsics::Intrinsic::ArrayMap)
                        if self.runs_lean()
                            && !self.count_instructions
                            && self.stack.depth() < self.frame_limit =>
                    {
                        self.map_by_native(window)
                    }
                    CallTarget::Intrinsic(intrinsic)
                        if matches!(
                            callee.argument_binding,
                            super::callback_binding::ArgumentBinding::Caller
                        ) =>
                    {
                        self.intrinsic_answer(intrinsic, window)
                    }
                    CallTarget::Native(id) => match self.registry.function_at(id)?.name {
                        "array_keys" => eval_pure_native(PureNative::ArrayKeys, window),
                        "in_array" => eval_pure_native(PureNative::InArray, window),
                        "is_numeric" => eval_pure_native(PureNative::IsNumeric, window),
                        _ => None,
                    },
                    _ => None,
                }
            })
    }

    /// `array_map('trim', $lines)`: the result when the callback is the name
    /// of a pure built-in that answers for every element.
    pub(super) fn map_by_native(&self, window: &[Option<Value>]) -> Option<Value> {
        let [Some(callback), Some(Value::Array(input))] = window else {
            return None;
        };
        if input.len() > super::execution_loop::YIELD_AFTER_STEPS {
            return None;
        }
        let name = callback.as_str_bytes()?;
        let id = self.registry.function_named(NameHash::of(name), name)?;
        let Some(PreparedPure::Pure(pure)) = prepared_pure(self.native_answer(id)) else {
            return None;
        };
        map_native_scalars(self.registry.function_at(id)?, pure, input)
    }

    /// `CodeTable::native_answer` of `id`, looked up when it is not known.
    #[inline]
    fn native_answer(&self, id: phera_extension_api::NativeId) -> u8 {
        let answer = self.code.native_answer(id);
        if answer != 0 {
            return answer;
        }
        let entry = self.registry.function_at(id);
        let answer = entry.map_or(1, |entry| prepared_answer(entry.name));
        self.code.set_native_answer(id, answer);
        answer
    }

    /// `compact()` in a function, of names that all are defined variables.
    fn compact_locals(&self, names: &[Option<Value>]) -> Option<Value> {
        let frame = self.frame_view(*self.stack.frames().last()?);
        // Code of a file can run in the global scope, which has more
        // variables than its frame.
        frame.function_id()?;
        let mut array = PhpArray::with_capacity_for_key(names.len(), names.first()?.as_ref());
        for name in names {
            let name = name.as_ref()?;
            let text = std::str::from_utf8(name.as_str_bytes()?).ok()?;
            if text == "this" {
                return None;
            }
            let register = frame.named_register(text)?;
            let value = self
                .registers
                .stored_at(frame.base() + register.index())?
                .as_ref()?
                .deref()
                .clone();
            let key = match name {
                Value::InternedStr(name) => phera_value::ArrayKey::Interned(name),
                Value::String(name) => phera_value::ArrayKey::String(name.clone()),
                _ => return None,
            };
            array.insert(key, value);
        }
        Some(Value::from(array))
    }

    /// The running frame with everything needed to read about it.
    pub(super) fn frame_view(
        &self,
        frame: super::frame::Frame,
    ) -> super::frame_view::FrameView<'_> {
        super::frame_view::FrameView {
            frame,
            code: self.code,
            extras: self.stack.current_extras(),
            called: self.stack.called(self.stack.depth().saturating_sub(1)),
            registers: self.registers,
            classes: self.classes,
        }
    }

    /// The answer of a question about the running call or a callable that
    /// loads no class and raises nothing.
    fn intrinsic_answer(
        &self,
        intrinsic: crate::intrinsics::Intrinsic,
        window: &[Option<Value>],
    ) -> Option<Value> {
        use crate::intrinsics::Intrinsic;
        fn global_name(name: &Value) -> Option<&str> {
            // The general call converts bytes that are not UTF-8 first.
            let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
            (!name.contains(':')).then(|| name.strip_prefix('\\').unwrap_or(name))
        }
        let named_function = |name: &Value| {
            global_name(name).map(|name| self.natives.functions.exists(self.registry, name))
        };
        match (intrinsic, window) {
            (Intrinsic::Defined, [Some(name)]) => {
                let name = global_name(name)?;
                let defined = self.constants.contains_key(name) || literal_constant(name).is_some();
                Some(Value::Bool(defined))
            }
            // An unknown or deprecated one has something to report.
            (Intrinsic::Constant, [Some(name)]) => {
                let name = global_name(name)?;
                literal_constant(name).or_else(|| {
                    let constant = self.constants.get(name)?;
                    constant
                        .deprecated
                        .is_none()
                        .then(|| constant.value.clone())
                })
            }
            (Intrinsic::FunctionExists, [Some(name)]) => named_function(name).map(Value::Bool),
            (Intrinsic::Compact, names) => self.compact_locals(names),
            (Intrinsic::IsCallable, [Some(value)]) => match value {
                Value::Object(object) if object.class.name() == "Closure" => {
                    Some(Value::Bool(true))
                }
                Value::Object(_) | Value::Array(_) | Value::Reference(_) => None,
                Value::String(_) | Value::InternedStr(_) => named_function(value).map(Value::Bool),
                _ => Some(Value::Bool(false)),
            },
            (Intrinsic::FuncNumArgs, []) => {
                let frame = *self.stack.current()?;
                self.code.local(frame.function)?;
                let parameters = self.code.facts(frame.function).parameters;
                let count = self.stack.current_extras().arguments.count;
                let count = count.unwrap_or_else(|| frame.arguments(parameters.into()));
                Some(Value::Int(count as i64))
            }
            _ => None,
        }
    }

    /// `CallNativeDirect` outside the loop's register window: of a function
    /// with more registers than the window has, or from compiled code.
    #[inline(never)]
    pub(super) fn call_native_direct<const GUARDED: bool>(
        &mut self,
        position: &Position,
        facts: &crate::function_facts::FunctionFacts,
        instruction: &Instruction,
    ) -> Step {
        let position = *position;
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let step = super::window_natives::call_in_window::<GUARDED, _>(
            &mut self.natives,
            self.code,
            self.classes,
            facts,
            instruction,
            None,
            slots,
        );
        match step {
            ScalarStep::Fallback => self.start_direct_loop(&position, facts, instruction),
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
        }
    }

    /// `Call` of a lean native function prepared by `InitCall` on arguments
    /// its parameters take as they are (see `Vm::call_lean_native`).
    #[inline(never)]
    fn lean_prepared(
        &mut self,
        position: Position,
        destination: Reg,
        call: crate::calls::prepared_call::PreparedCall,
        id: phera_extension_api::NativeId,
    ) -> Option<Step> {
        if !self.runs_lean() || !call.is_plain() {
            return None;
        }
        let entry = self.registry.function_at(id)?;
        let count = call.sent as usize;
        if count > LEAN_ARGUMENTS
            || count < entry.min_args()
            || entry.max_args().is_some_and(|max| count > max)
        {
            return None;
        }
        let registry = self.registry;
        self.run_lean(
            position,
            id,
            (call.base(), count),
            Some(call.start()),
            destination,
            |values, _| {
                if !accepts_lean_window(registry, *entry, values) {
                    return None;
                }
                match entry.handler {
                    NativeFn::Lean(body) => Some(Selected::Body(LeanBody::of(registry, id, body))),
                    NativeFn::Async(_) | NativeFn::Sync(_) => select_lean(registry, id, values),
                    _ => None,
                }
            },
        )
    }

    /// `Call` of a native function prepared by `InitCall` (an unqualified
    /// call in a namespace whose argument is itself a call,
    /// `strlen($container->resolve($id))`, or a call through a name the
    /// file linked): a pure built-in on exact-typed arguments is answered
    /// here instead of leaving the loop for `Vm::call_lean_native`.
    #[inline(never)]
    pub(super) fn call_prepared_native<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        call: crate::calls::prepared_call::PreparedCall,
        id: phera_extension_api::NativeId,
    ) -> Step {
        let answer = self.native_answer(id);
        if answer == 1
            && let Some(step) = self.lean_prepared(position, destination, call, id)
        {
            return step;
        }
        if call.is_plain()
            && let Some(pure) = prepared_pure(answer)
            && let Some(entry) = self.registry.function_at(id)
        {
            let count = call.sent as usize;
            let max = entry.max_args().unwrap_or(usize::MAX);
            if count >= entry.min_args() && count <= max {
                let result = match pure {
                    PreparedPure::Strlen if count == 1 => self
                        .registers
                        .string_at(call.base())
                        .map(|s| Value::Int(s.len() as i64)),
                    PreparedPure::Strlen => None,
                    PreparedPure::Pure(pure) => self.eval_registers(pure, call.base(), count),
                };
                if let Some(result) = result
                    && !self
                        .registers
                        .one(position.frame.base() + destination.index())
                        .as_slice()
                        .is_empty()
                {
                    self.stack.pop_plain();
                    self.registers.truncate(call.start());
                    let slots = &mut self.registers.tail_mut(position.frame.base());
                    return match store::<GUARDED, _>(slots, destination, result) {
                        ScalarStep::Complete | ScalarStep::Released => {
                            if self.spend_work() {
                                self.publish(position.ip);
                                return Step::Yield;
                            }
                            Step::Done(position.ip)
                        }
                        ScalarStep::Fallback => Step::Slow,
                    };
                }
            }
        }
        // More arguments than the quick answer takes, or of other types:
        // `max(...$numbers)`.
        if answer != 1
            && let Some(step) = self.lean_prepared(position, destination, call, id)
        {
            return step;
        }
        Step::Slow
    }

    /// `InLiteralArray`: `in_array($needle, ['a', 'b', ...], $strict)` in the loop.
    #[inline(never)]
    pub(super) fn in_literal_array<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (needle, haystack, strict): (Reg, ConstId, bool),
    ) -> Step {
        let base = position.frame.base();
        let found = {
            let Some(Value::Array(values)) = self
                .code
                .cache(position.frame.function)
                .constants
                .get(haystack.index())
            else {
                return Step::Slow;
            };
            let operand = self.registers.one(base + needle.index());
            let [Some(needle_slot)] = operand.as_slice() else {
                return Step::Slow;
            };
            let needle_val = needle_slot.deref();
            match literal_contains(values, &needle_val, strict) {
                Some(found) => found,
                None => return Step::Slow,
            }
        };
        let slots = &mut self.registers.tail_mut(base);
        match store::<GUARDED, _>(slots, destination, Value::Bool(found)) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }
}

/// Whether the literal array `values` (`in_array($x, [...])`) holds
/// `needle`, as [`Machine::in_literal_array`] answers it; `None` for a
/// loose comparison it leaves to the VM.
#[inline]
pub(crate) fn literal_contains(values: &PhpArray, needle: &Value, strict: bool) -> Option<bool> {
    Some(match needle {
        Value::InternedStr(needle) => values.values().any(|value| match value {
            Value::InternedStr(other) => {
                std::ptr::eq(*other, *needle) || other.as_bytes() == needle.as_bytes()
            }
            Value::String(other) => other.as_bytes() == needle.as_bytes(),
            _ => false,
        }),
        Value::String(needle) => values.values().any(|value| {
            value
                .as_str_bytes()
                .is_some_and(|other| other == needle.as_bytes())
        }),
        Value::Int(needle) if strict => values
            .values()
            .any(|value| matches!(value, Value::Int(value) if value == needle)),
        _ if strict => false,
        _ => return None,
    })
}

impl Machine<'_> {
    /// The register window already forms the argument slice.
    #[inline]
    fn eval_registers(&self, pure: PureNative, base: usize, count: usize) -> Option<Value> {
        self.registers
            .with_arguments(base, count, |args| eval_pure_native(pure, args))
    }

    /// `CallNativeDirect` of symbol `symbol` of `function`'s file from a
    /// direct form (`crate::native_aot::direct`), with the arguments
    /// `values`: the pure built-in's answer, as
    /// [`Self::call_native_direct`] computes it, or `None` (not linked in
    /// this request yet, not a pure built-in, arguments it leaves to the
    /// call).
    #[inline(never)]
    pub(crate) fn direct_pure_native(
        &self,
        function: crate::code_table::FunctionIndex,
        symbol: SymbolId,
        values: &[Option<Value>],
    ) -> Option<Value> {
        let link = self.code.cache(function).direct_native(symbol.index())?;
        let pure = link.pure?;
        if !link.takes(values.len()) {
            return None;
        }
        eval_pure_native(pure, values)
    }
}

#[inline(always)]
pub(super) fn as_int(value: &Value) -> Option<i64> {
    match value {
        Value::Int(n) => Some(*n),
        _ => None,
    }
}

/// A native function that `call_prepared_native` answers in the loop.
#[derive(Clone, Copy)]
enum PreparedPure {
    Strlen,
    Pure(PureNative),
}

/// `CodeTable::native_answer` for a built-in's name: `2` for `strlen`,
/// `3 + n` for the pure built-in `n` (see [`PureNative::for_name`]), `1` for
/// any other.
#[cold]
#[inline(never)]
fn prepared_answer(name: &str) -> u8 {
    if name == "strlen" {
        return 2;
    }
    PureNative::for_name(name).map_or(1, |pure| pure as u8 + 3)
}

/// The built-in a non-zero `native_answer` names.
#[inline]
fn prepared_pure(answer: u8) -> Option<PreparedPure> {
    match answer {
        2 => Some(PreparedPure::Strlen),
        3.. => PureNative::from_index(answer - 3).map(PreparedPure::Pure),
        _ => None,
    }
}

/// Dispatch by arity once. Only this small adapter depends on whether the
/// caller holds contiguous slots or borrows each slot separately.
#[inline]
pub(crate) fn eval_pure_native(pure: PureNative, values: &[Option<Value>]) -> Option<Value> {
    eval_slots(pure, values)
}

#[inline]
pub(crate) fn eval_borrowed(pure: PureNative, values: &[&Option<Value>]) -> Option<Value> {
    eval_slots(pure, values)
}

#[inline]
fn eval_slots(
    pure: PureNative,
    values: &[impl std::borrow::Borrow<Option<Value>>],
) -> Option<Value> {
    match values {
        [a] => eval_one(pure, a.borrow().as_ref()?),
        [a, b] => eval_two(pure, a.borrow().as_ref()?, b.borrow().as_ref()?),
        [a, b, c] => eval_three(
            pure,
            a.borrow().as_ref()?,
            b.borrow().as_ref()?,
            c.borrow().as_ref()?,
        ),
        _ => None,
    }
}

/// Only already-resolved callbacks reach here. Build the result privately so a
/// later reference, coercion or diagnostic can restart with the original call.
#[inline(never)]
fn map_native_scalars(
    entry: &phera_extension_api::FunctionEntry,
    pure: PureNative,
    input: &PhpArray,
) -> Option<Value> {
    entry.handler.sync_body()?;
    if entry.min_args() > 1 {
        return None;
    }
    let mask = super::native_signature::exact_types(entry.params.first()?);
    let map = |value: &Value| {
        if matches!(value, Value::Array(_) | Value::Object(_))
            || !mask.intersects(crate::types::own_type(value))
        {
            return None;
        }
        eval_one(pure, value)
    };
    if let Some((0, slots)) = input.dense_slots() {
        let mut result = Vec::with_capacity(slots.len());
        for value in slots {
            result.push(Some(map(value.as_ref()?)?));
        }
        return Some(Value::from(PhpArray::from_list_slots(result)));
    }
    let mut result = input.with_capacity_like(input.len());
    for (key, value) in input.iter() {
        result.insert(key, map(value)?);
    }
    Some(Value::from(result))
}

/// A string of the same length as `bytes`: these bytes after `edit`.
fn edited(bytes: &[u8], edit: impl Fn(&mut [u8])) -> Value {
    if let [byte] = bytes {
        let mut byte = [*byte];
        edit(&mut byte);
        return Value::from(&byte[..]);
    }
    let text = phera_value::PhpString::filled(bytes.len(), |text| {
        text.copy_from_slice(bytes);
        edit(text);
    });
    Value::from(text.unwrap_or_else(|| {
        // Without the memory, the ordinary allocation reports that.
        let mut text = bytes.to_vec();
        edit(&mut text);
        text.into()
    }))
}

/// After a pure native call, another call may take its operands directly
/// from locals. The scratch range must be empty both before and after the
/// call. This also rejects a source that depends on a preceding move.
/// A decline leaves the PC at the first move, before any argument load.
pub(super) fn borrowed_native<const FIXED: bool>(
    cache: &crate::unit_caches::UnitCache,
    code: &[Instruction],
    slots: &super::registers::Tail<'_, FIXED>,
) -> Option<(usize, Reg, Value)> {
    use Instruction as I;
    let [I::Move { dst: first, src }, rest @ ..] = code else {
        return None;
    };
    let second = match rest.first()? {
        I::Move { dst, src } if first.0.checked_add(1) == Some(dst.0) => Some(*src),
        _ => None,
    };
    let offset = 1 + usize::from(second.is_some());
    let flag = match code.get(offset)? {
        I::LoadBool { dst, value } if second.is_some() && first.0.checked_add(2) == Some(dst.0) => {
            Some(*value)
        }
        _ => None,
    };
    let n = offset + usize::from(flag.is_some());
    let I::CallNativeDirect {
        function,
        args,
        count,
        dst,
        ..
    } = *code.get(n)?
    else {
        return None;
    };
    if args != *first || usize::from(count) != n || !slots.empty_range(args.index(), n) {
        return None;
    }
    let link = cache.direct_native(function.index())?;
    if !link.runs_in_place(n) {
        return None;
    }
    let pure = link.pure?;
    let operand = |reg| super::registers::borrow_operand(slots.stored(reg)?);
    let first = operand(*src)?;
    let value = if let Some(reg) = second {
        let second = operand(reg)?;
        match flag {
            Some(flag) => eval_three(pure, &first, &second, &Value::Bool(flag))?,
            None => eval_two(pure, &first, &second)?,
        }
    } else {
        eval_one(pure, &first)?
    };
    Some((n + 1, dst, value))
}

fn eval_one(pure: PureNative, value: &Value) -> Option<Value> {
    match pure {
        PureNative::Trim | PureNative::Ltrim | PureNative::Rtrim => {
            eval_trim(pure, value, DEFAULT_TRIM_BYTES)
        }
        PureNative::Ord => {
            let bytes = value.as_str_bytes()?;
            // PHP 8.5 emits a deprecation for empty or multi-byte strings.
            if bytes.len() != 1 {
                return None;
            }
            Some(Value::Int(i64::from(bytes[0])))
        }
        PureNative::Chr => {
            let codepoint = as_int(value)?;
            // PHP 8.5 emits a deprecation outside 0..=255.
            if !(0..=255).contains(&codepoint) {
                return None;
            }
            Some(Value::from(&[codepoint as u8][..]))
        }
        // An int argument only: a float or numeric string is coerced, with
        // possible deprecations, by the general handler.
        PureNative::Dechex | PureNative::Decbin | PureNative::Decoct => {
            let bits = match pure {
                PureNative::Dechex => 4,
                PureNative::Decoct => 3,
                _ => 1,
            };
            Some(Value::String(power_of_two_digits(
                as_int(value)? as u64,
                bits,
            )))
        }
        PureNative::Abs => match value {
            Value::Int(n) => match n.checked_abs() {
                Some(abs) => Some(Value::Int(abs)),
                None => Some(Value::Float(-(*n as f64))),
            },
            Value::Double(f) => Some(Value::Float(f.get().abs())),
            _ => None,
        },
        PureNative::ArrayKeys => {
            let Value::Array(array) = value else {
                return None;
            };
            if array.is_empty() {
                return Some(Value::empty_array());
            }
            Some(Value::from(array.keys_list()))
        }
        PureNative::ArrayValues => {
            let Value::Array(array) = value else {
                return None;
            };
            Some(Value::Array(phera_value::PhpArray::values_list(array)))
        }
        PureNative::Strtoupper => {
            let bytes = value.as_str_bytes()?;
            if !bytes.iter().any(u8::is_ascii_lowercase) {
                return Some(value.clone());
            }
            Some(edited(bytes, <[u8]>::make_ascii_uppercase))
        }
        PureNative::Strtolower => {
            let bytes = value.as_str_bytes()?;
            if !bytes.iter().any(u8::is_ascii_uppercase) {
                return Some(value.clone());
            }
            Some(edited(bytes, <[u8]>::make_ascii_lowercase))
        }
        PureNative::Ucfirst | PureNative::Lcfirst => {
            let bytes = value.as_str_bytes()?;
            let Some(&first) = bytes.first() else {
                return Some(value.clone());
            };
            let changed = match pure {
                PureNative::Ucfirst => first.to_ascii_uppercase(),
                _ => first.to_ascii_lowercase(),
            };
            if changed == first {
                return Some(value.clone());
            }
            Some(edited(bytes, |text| text[0] = changed))
        }
        PureNative::Strrev => Some(edited(value.as_str_bytes()?, <[u8]>::reverse)),
        PureNative::IsNull
        | PureNative::IsBool
        | PureNative::IsInt
        | PureNative::IsFloat
        | PureNative::IsString
        | PureNative::IsArray => {
            let is = match (pure, value) {
                (_, Value::Reference(_)) => return None,
                (PureNative::IsNull, Value::Null)
                | (PureNative::IsBool, Value::Boolean(_))
                | (PureNative::IsInt, Value::Int(_))
                | (PureNative::IsFloat, Value::Double(_))
                | (PureNative::IsString, Value::String(_) | Value::InternedStr(_))
                | (PureNative::IsArray, Value::Array(_)) => true,
                _ => false,
            };
            Some(Value::Bool(is))
        }
        // An object is iterable when it is `Traversable`: the general
        // handler's question.
        PureNative::IsIterable => match value {
            Value::Array(_) => Some(Value::Bool(true)),
            Value::Object(_) | Value::Reference(_) => None,
            _ => Some(Value::Bool(false)),
        },
        PureNative::IsNumeric => {
            let numeric = match value {
                Value::Int(_) | Value::Double(_) => true,
                Value::InternedStr(string) => {
                    string.numeric_key().is_some() || phera_value::is_numeric(string.as_bytes())
                }
                Value::String(string) => phera_value::is_numeric(string.as_bytes()),
                Value::Reference(_) => return None,
                _ => false,
            };
            Some(Value::Bool(numeric))
        }
        PureNative::ArrayFirst | PureNative::ArrayLast => {
            let Value::Array(array) = value else {
                return None;
            };
            let end = match pure {
                PureNative::ArrayFirst => array.first(),
                _ => array.last(),
            };
            match end {
                None => Some(Value::Null),
                Some((_, value)) if !value.is_reference() => Some(value.clone()),
                Some(_) => None,
            }
        }
        PureNative::ArrayKeyFirst | PureNative::ArrayKeyLast => {
            let Value::Array(array) = value else {
                return None;
            };
            let end = match pure {
                PureNative::ArrayKeyFirst => array.first(),
                _ => array.last(),
            };
            Some(end.map_or(Value::Null, |(key, _)| Value::from(key)))
        }
        _ => None,
    }
}

fn eval_two(pure: PureNative, first: &Value, second: &Value) -> Option<Value> {
    match pure {
        PureNative::StrStartsWith => Some(Value::Bool(
            first.as_str_bytes()?.starts_with(second.as_str_bytes()?),
        )),
        PureNative::StrEndsWith => Some(Value::Bool(
            first.as_str_bytes()?.ends_with(second.as_str_bytes()?),
        )),
        PureNative::StrContains => Some(Value::Bool(
            search_bytes(first.as_str_bytes()?, second.as_str_bytes()?).is_some(),
        )),
        PureNative::Strpos | PureNative::Strrpos => {
            eval_position(pure, first.as_str_bytes()?, second.as_str_bytes()?, 0)
        }
        PureNative::Substr => eval_substr(first.as_str_bytes()?, as_int(second)?, None),
        PureNative::Trim | PureNative::Ltrim | PureNative::Rtrim => {
            let chars = second.as_str_bytes()?;
            // Ranges like `"a..z"` or invalid `..` warnings fall back.
            if chars.windows(2).any(|w| w == b"..") {
                return None;
            }
            eval_trim(pure, first, chars)
        }
        PureNative::InArray => in_array(first, second, false),
        PureNative::Explode => {
            eval_explode(first.as_str_bytes()?, second.as_str_bytes()?, usize::MAX)
        }
        PureNative::ArrayKeyExists => {
            let Value::Array(array) = second else {
                return None;
            };
            let found = match first {
                Value::Int(k) => array.get_int(*k).is_some(),
                Value::Boolean(k) => array.get_int(i64::from(k.get())).is_some(),
                Value::InternedStr(k) => array.contains_interned(k),
                Value::String(k) => array.get_str(k).is_some(),
                _ => return None,
            };
            Some(Value::Bool(found))
        }
        PureNative::Implode => {
            let Value::Array(array) = second else {
                return None;
            };
            let glue = first.as_str_bytes()?;
            if array.len() >= 16
                && let Some((_, slots)) = array.dense_slots()
                && let Some(joined) = join_strings(glue, slots)
            {
                return Some(joined);
            }
            // Each piece is read once, into the result's own inline buffer
            // while it fits (see `StringBuilder`).
            let mut out = phera_value::StringBuilder::new();
            for (idx, value) in array.values().enumerate() {
                if idx > 0 {
                    out.push(glue);
                }
                match value {
                    Value::InternedStr(s) => out.push(s.as_bytes()),
                    Value::String(s) => out.push(s.as_bytes()),
                    Value::Int(n) => out.push_integer(*n),
                    Value::Boolean(Flag::True) => out.push(b"1"),
                    Value::Boolean(Flag::False) | Value::Null => {}
                    _ => return None,
                }
            }
            Some(Value::from(out))
        }
        PureNative::ArrayMerge => {
            let (Value::Array(a), Value::Array(b)) = (first, second) else {
                return None;
            };
            let merged = PhpArray::merged([a, b].into_iter());
            if merged.is_empty() && phera_value::memory::is_exceeded() {
                return None;
            }
            Some(Value::Array(merged))
        }
        PureNative::StrRepeat => {
            let bytes = first.as_str_bytes()?;
            let times = usize::try_from(as_int(second)?).ok()?;
            // A negative count throws, and a long result is the general
            // handler's to allocate against the memory limit.
            let length = bytes.len().checked_mul(times)?;
            if length > MAX_PURE_REPEAT {
                return None;
            }
            Some(Value::from(repeat_bytes(bytes, times, length)))
        }
        PureNative::Strcasecmp => Some(compare_ignoring_case(
            first.as_str_bytes()?,
            second.as_str_bytes()?,
        )),
        _ => None,
    }
}

#[inline]
fn eval_three(pure: PureNative, first: &Value, second: &Value, third: &Value) -> Option<Value> {
    match pure {
        PureNative::Strpos | PureNative::Strrpos => eval_position(
            pure,
            first.as_str_bytes()?,
            second.as_str_bytes()?,
            as_int(third)?,
        ),
        PureNative::Substr => {
            let length = match third {
                Value::Null => None,
                Value::Int(n) => Some(*n),
                _ => return None,
            };
            eval_substr(first.as_str_bytes()?, as_int(second)?, length)
        }
        PureNative::InArray => {
            let Value::Boolean(strict) = third else {
                return None;
            };
            in_array(first, second, strict.get())
        }
        PureNative::Explode => {
            // A limit of 0 is 1. Negative limits need the general handler.
            let limit = usize::try_from(as_int(third)?).ok()?.max(1);
            eval_explode(first.as_str_bytes()?, second.as_str_bytes()?, limit)
        }
        PureNative::StrReplace => {
            let search_bytes = first.as_str_bytes()?;
            let replace_bytes = second.as_str_bytes()?;
            let subject_bytes = third.as_str_bytes()?;
            if subject_bytes.len() > SHORT_TEXT {
                return None;
            }
            if search_bytes.is_empty() {
                return Some(third.clone());
            }
            let Some(first) = find_bytes(subject_bytes, search_bytes) else {
                return Some(third.clone());
            };
            let mut out = phera_value::StringBuilder::new();
            out.push(&subject_bytes[..first]);
            out.push(replace_bytes);
            let mut rest = &subject_bytes[first + search_bytes.len()..];
            while let Some(pos) = find_bytes(rest, search_bytes) {
                out.push(&rest[..pos]);
                out.push(replace_bytes);
                rest = &rest[pos + search_bytes.len()..];
            }
            out.push(rest);
            Some(Value::String(out.finish()))
        }
        _ => None,
    }
}

#[inline]
fn eval_position(pure: PureNative, haystack: &[u8], needle: &[u8], offset: i64) -> Option<Value> {
    match pure {
        PureNative::Strpos => {
            let start = contained_offset(haystack.len(), offset)?;
            Some(match search_bytes(&haystack[start..], needle) {
                Some(pos) => Value::Int((start + pos) as i64),
                None => Value::Bool(false),
            })
        }
        PureNative::Strrpos => {
            let len = haystack.len();
            let pos = if offset >= 0 {
                let start = contained_offset(len, offset)?;
                rfind_bytes(&haystack[start..], needle).map(|p| start + p)
            } else {
                let limit = contained_offset(len, offset)?;
                if needle.is_empty() {
                    Some(limit)
                } else {
                    let end = limit.saturating_add(needle.len()).min(len);
                    rfind_bytes(&haystack[..end], needle)
                }
            };
            Some(match pos {
                Some(p) => Value::Int(p as i64),
                None => Value::Bool(false),
            })
        }
        _ => None,
    }
}

#[inline]
fn eval_substr(string: &[u8], offset: i64, length: Option<i64>) -> Option<Value> {
    let range = clamped_range(string.len(), offset, length);
    Some(Value::from(&string[range]))
}

fn eval_explode(sep: &[u8], subject: &[u8], limit: usize) -> Option<Value> {
    if sep.is_empty() || subject.len() > SHORT_TEXT {
        return None;
    }
    let parts = match sep {
        [byte] => 1 + subject.iter().filter(|other| *other == byte).count(),
        _ => 4,
    };
    let mut rest = subject;
    let mut done = 0;
    let before_last = std::iter::from_fn(|| {
        if done + 1 >= limit {
            return None;
        }
        let pos = find_bytes(rest, sep)?;
        done += 1;
        let part = &rest[..pos];
        rest = &rest[pos + sep.len()..];
        Some(Value::from(part))
    });
    let mut slots = Vec::with_capacity(parts.min(limit));
    slots.extend(before_last.map(Some));
    slots.push(Some(Value::from(rest)));
    Some(Value::from(PhpArray::from_list_slots(slots)))
}

/// Exact argument types are already known. Loose comparisons involving an
/// object or two arrays can invoke PHP code, so leave those pairs to the
/// general handler. Search in order so an earlier match wins over a later
/// comparison that could run PHP code or raise an error.
#[inline(never)]
fn in_array(needle: &Value, haystack: &Value, strict: bool) -> Option<Value> {
    let Value::Array(haystack) = haystack else {
        return None;
    };
    if needle.is_reference() || (!strict && needle.is_object()) {
        return None;
    }
    if let Some((_, slots)) = haystack.dense_slots() {
        // A membership test needs neither the key of a match nor an
        // iterator over map entries. Dense slots contain no holes.
        return contains_value(slots.iter().flatten(), needle, strict);
    }
    contains_value(haystack.values(), needle, strict)
}

fn contains_value<'a>(
    candidates: impl Iterator<Item = &'a Value>,
    needle: &Value,
    strict: bool,
) -> Option<Value> {
    let bytes = needle.as_str_bytes();
    let mut numeric = None;
    for slot in candidates {
        let borrowed;
        let candidate = if slot.is_reference() {
            borrowed = slot.try_deref().ok()?;
            &*borrowed
        } else {
            slot
        };
        let equal = match (needle, candidate, bytes) {
            (Value::Int(left), Value::Int(right), _) => left == right,
            (Value::InternedStr(left), Value::InternedStr(right), _)
                if std::ptr::eq(*left, *right) =>
            {
                true
            }
            (_, Value::Int(right), Some(text)) if !strict => {
                // A nonnumeric string cannot match an integer's decimal spelling.
                match *numeric.get_or_insert_with(|| numeric_string(needle, text)) {
                    Some(phera_value::NumVal::Int(i)) => i == *right,
                    Some(phera_value::NumVal::Float(f)) => f == *right as f64,
                    None => false,
                }
            }
            (_, _, Some(text)) if strict => candidate.as_str_bytes() == Some(text),
            _ if strict && matches!(needle, Value::Int(_)) => false,
            _ if strict => matches!(
                phera_value::strict_equals(needle, candidate, &mut NoDiagnostics).ok()?,
                Value::Boolean(Flag::True)
            ),
            _ if candidate.is_object()
                || matches!((needle, candidate), (Value::Array(_), Value::Array(_))) =>
            {
                return None;
            }
            _ => {
                if let (Some(left), Some(right)) = (bytes, candidate.as_str_bytes()) {
                    left == right
                        || (left.first().is_some_and(|byte| *byte <= b'9')
                            && right.first().is_some_and(|byte| *byte <= b'9')
                            && phera_value::smart_strcmp(left, right) == 0)
                } else {
                    matches!(
                        phera_value::loose_equals(needle, candidate, &mut NoDiagnostics).ok()?,
                        Value::Boolean(Flag::True)
                    )
                }
            }
        };
        if equal {
            return Some(Value::Bool(true));
        }
    }
    Some(Value::Bool(false))
}

/// Classify a search needle only when the first integer is reached.
/// Noncanonical numeric strings such as "01" still need the full parser.
fn numeric_string(needle: &Value, bytes: &[u8]) -> Option<phera_value::NumVal> {
    if let Value::InternedStr(name) = needle
        && let Some(number) = name.numeric_key()
    {
        return Some(phera_value::NumVal::Int(number));
    }
    if bytes.first().is_none_or(|b| *b > b'9') {
        return None;
    }
    let parsed = phera_value::parse_numeric(bytes);
    parsed.value.filter(|_| parsed.exact)
}

/// The longest `str_repeat` result answered in the loop.
const MAX_PURE_REPEAT: usize = 1 << 16;

/// `bytes` `times` times, `length` bytes in all, copied by doubling.
fn repeat_bytes(bytes: &[u8], times: usize, length: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(length);
    match bytes {
        [] => {}
        [byte] => out.resize(length, *byte),
        _ if times > 0 => {
            out.extend_from_slice(bytes);
            while out.len() < length {
                let take = out.len().min(length - out.len());
                out.extend_from_within(..take);
            }
        }
        _ => {}
    }
    out
}

/// `strcasecmp`: the difference of the first unequal bytes, lowercased,
/// else -1, 0 or 1 by length.
fn compare_ignoring_case(left: &[u8], right: &[u8]) -> Value {
    for (&left, &right) in left.iter().zip(right) {
        let (left, right) = (left.to_ascii_lowercase(), right.to_ascii_lowercase());
        if left != right {
            return Value::Int(i64::from(left) - i64::from(right));
        }
    }
    Value::Int(match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    })
}

fn eval_trim(pure: PureNative, original_val: &Value, chars: &[u8]) -> Option<Value> {
    let original = original_val.as_str_bytes()?;
    let mut trimmed = original;
    if pure != PureNative::Rtrim {
        let start = trimmed
            .iter()
            .position(|b| !chars.contains(b))
            .unwrap_or(trimmed.len());
        trimmed = &trimmed[start..];
    }
    if pure != PureNative::Ltrim {
        let end = trimmed
            .iter()
            .rposition(|b| !chars.contains(b))
            .map_or(0, |last| last + 1);
        trimmed = &trimmed[..end];
    }
    if trimmed.len() == original.len() {
        Some(original_val.clone())
    } else {
        Some(Value::from(trimmed))
    }
}

/// Slice membership uses the standard library's vectorized byte search.
/// Check one block at a time so an early match still stops the scan.
#[inline]
fn search_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    let Some(&first) = needle.first() else {
        return Some(0);
    };
    let mut rest = haystack;
    while let Some((block, tail)) = rest.split_first_chunk::<64>() {
        if block.contains(&first) {
            break;
        }
        rest = tail;
    }
    find_bytes(rest, needle).map(|pos| haystack.len() - rest.len() + pos)
}

#[inline]
fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() == 1 {
        let b = needle[0];
        return haystack.iter().position(|&x| x == b);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    let first = needle[0];
    let limit = haystack.len() - needle.len();
    let mut i = 0;
    while i <= limit {
        if let Some(rel) = haystack[i..=limit].iter().position(|&x| x == first) {
            let pos = i + rel;
            if &haystack[pos..pos + needle.len()] == needle {
                return Some(pos);
            }
            i = pos + 1;
        } else {
            break;
        }
    }
    None
}

#[inline]
fn rfind_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() {
        return Some(haystack.len());
    }
    if needle.len() == 1 {
        let b = needle[0];
        return haystack.iter().rposition(|&x| x == b);
    }
    if needle.len() > haystack.len() {
        return None;
    }
    let first = needle[0];
    let limit = haystack.len() - needle.len();
    let mut end = limit + 1;
    while end > 0 {
        if let Some(pos) = haystack[..end].iter().rposition(|&x| x == first) {
            if &haystack[pos..pos + needle.len()] == needle {
                return Some(pos);
            }
            end = pos;
        } else {
            break;
        }
    }
    None
}

#[inline]
fn contained_offset(len: usize, offset: i64) -> Option<usize> {
    let resolved = if offset < 0 {
        i128::from(len as i64) + i128::from(offset)
    } else {
        i128::from(offset)
    };
    if resolved < 0 || resolved > len as i128 {
        None
    } else {
        Some(resolved as usize)
    }
}

#[inline]
fn clamped_range(len: usize, offset: i64, length: Option<i64>) -> std::ops::Range<usize> {
    let len_i = len as i128;
    let start = if offset < 0 {
        (len_i + i128::from(offset)).max(0)
    } else {
        i128::from(offset).min(len_i)
    };
    let end = match length {
        None => len_i,
        Some(n) if n < 0 => (len_i + i128::from(n)).max(start),
        Some(n) => (start + i128::from(n)).min(len_i),
    };
    (start as usize)..(end as usize)
}

/// `true`, `false` and `null` in any case, which are no entries of the
/// constant table.
fn literal_constant(name: &str) -> Option<Value> {
    if name.eq_ignore_ascii_case("true") {
        Some(Value::Bool(true))
    } else if name.eq_ignore_ascii_case("false") {
        Some(Value::Bool(false))
    } else if name.eq_ignore_ascii_case("null") {
        Some(Value::Null)
    } else {
        None
    }
}

/// Large lists of strings can fill one buffer without growing it between
/// pieces. Decline before allocation for any value that needs conversion.
fn join_strings(glue: &[u8], slots: &[Option<Value>]) -> Option<Value> {
    let separators = glue.len().checked_mul(slots.len().saturating_sub(1))?;
    let length = slots.iter().try_fold(separators, |length, slot| {
        length.checked_add(slot.as_ref()?.as_str_bytes()?.len())
    })?;
    let string = phera_value::PhpString::filled(length, |mut out| {
        for (index, slot) in slots.iter().enumerate() {
            if index != 0 {
                let (separator, tail) = out.split_at_mut(glue.len());
                separator.copy_from_slice(glue);
                out = tail;
            }
            let bytes = slot
                .as_ref()
                .and_then(Value::as_str_bytes)
                .expect("checked string");
            let (piece, tail) = out.split_at_mut(bytes.len());
            piece.copy_from_slice(bytes);
            out = tail;
        }
    })?;
    Some(Value::String(string))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contiguous_and_borrowed_slots_preserve_optional_arguments() {
        let args = [
            Some(Value::from(" abc ")),
            Some(Value::Int(1)),
            Some(Value::Null),
        ];
        let borrowed = args.each_ref();
        for (pure, count, expected) in [
            (PureNative::Trim, 1, &b"abc"[..]),
            (PureNative::Substr, 2, &b"abc "[..]),
            (PureNative::Substr, 3, &b"abc "[..]),
        ] {
            for result in [
                eval_pure_native(pure, &args[..count]),
                eval_borrowed(pure, &borrowed[..count]),
            ] {
                assert_eq!(
                    result.as_ref().and_then(Value::as_str_bytes),
                    Some(expected)
                );
            }
        }
    }

    #[test]
    fn undefined_and_reference_arguments_decline_without_reading_the_cell() {
        let cell = phera_value::Shared::new(std::cell::RefCell::new(Value::Int(1)));
        let _writer = cell.borrow_mut();
        for length in [None, Some(Value::Reference(cell.clone()))] {
            let args = [Some(Value::from("abc")), Some(Value::Int(1)), length];
            assert!(eval_pure_native(PureNative::Substr, &args).is_none());
            assert!(eval_borrowed(PureNative::Substr, &args.each_ref()).is_none());
        }
    }
}
