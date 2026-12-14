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

use std::rc::Rc;

use phera_bytecode::{ConstId, NativeArgument, NativeSiteId, Reg, SymbolId};
use phera_value::{NoDiagnostics, PhpArray, Value, power_of_two_digits};

use phera_extension_api::{NativeFn, SyncBody};

use crate::calls::call_state::CallTarget;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::lean_natives::LEAN_ARGUMENTS;
use crate::calls::prepared_call::{CallFlags, PreparedCall};
use crate::calls::sync_native::{NativeLink, PureNative, accepts_lean_window};
use crate::classes::Class;
use crate::fast::{ScalarStep, store};

const DEFAULT_TRIM_BYTES: &[u8] = b" \n\r\t\x0b\0";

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
        if matches!(
            self.stack.top_callee().map(|callee| &callee.target),
            Some(CallTarget::Intrinsic(
                crate::intrinsics::Intrinsic::CallUserFunc
            ))
        ) {
            return self
                .forward_closure(position, destination, call)
                .unwrap_or(Step::Slow);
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
        let window = self.registers.window(call.base(), count);
        match self.stack.top_callee()?.target {
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::ArrayMap)
                if self.runs_lean()
                    && !self.count_instructions
                    && self.stack.depth() < self.frame_limit
                    && !self.ids.has_due() =>
            {
                let [Some(Value::Object(callback)), Some(Value::Array(input))] = window else {
                    return None;
                };
                if input.len() > super::execution_loop::YIELD_AFTER_STEPS {
                    return None;
                }
                let native = callback.native.try_borrow().ok()?;
                let closure = native
                    .as_ref()?
                    .downcast_ref::<crate::closures::ClosureState>()?;
                if closure.origin != crate::closures::ClosureOrigin::Lexical {
                    return None;
                }
                super::native_loops::map_binary_values(
                    self.code,
                    closure.callee.user_function()?,
                    &closure.captures,
                    input,
                )
                .map(Value::from)
            }
            CallTarget::Native(id) => match self.registry.function_at(id)?.name {
                // Empty searches still validate the callable. Only a
                // Closure is known callable without running PHP or loading
                // a class. A non-empty search needs the callback loop.
                name @ ("array_find" | "array_find_key" | "array_any" | "array_all") => {
                    let [Some(Value::Array(input)), Some(Value::Object(callback))] = window else {
                        return None;
                    };
                    if !input.is_empty() || callback.class.name() != "Closure" {
                        return None;
                    }
                    Some(match name {
                        "array_any" => Value::Bool(false),
                        "array_all" => Value::Bool(true),
                        _ => Value::Null,
                    })
                }
                "array_keys" => eval_pure_native(PureNative::ArrayKeys, window),
                "in_array" => eval_pure_native(PureNative::InArray, window),
                "is_numeric" => eval_pure_native(PureNative::IsNumeric, window),
                _ => None,
            },
            _ => None,
        }
    }

    /// Only resolve classes already present in the request. A miss may
    /// autoload a class or emit a warning through the general intrinsic.
    pub(crate) fn loaded_class<'a>(&'a self, value: &'a Value) -> Option<&'a Class> {
        match value {
            Value::Object(object) => object.class.as_any().downcast_ref::<Class>(),
            name => self
                .classes
                .get_ref(std::str::from_utf8(name.as_str_bytes()?).ok()?)
                .map(Rc::as_ref),
        }
    }

    /// `CallNativeDirect` of a pure built-in already linked in the unit cache.
    #[inline(never)]
    pub(super) fn call_native_direct<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbol: SymbolId,
        (args, count): (Reg, u16),
        destination: Reg,
    ) -> Step {
        let cache = self.code.cache(position.frame.function);
        let Some(link) = cache.direct_native(symbol.index()) else {
            return Step::Slow;
        };
        let count = usize::from(count);
        if !link.takes(count) {
            return Step::Slow;
        }
        let base = position.frame.base();
        let arg_base = base + args.index();
        let Some(pure) = link.pure else {
            return self.lean_direct(position, link, (arg_base, count), destination);
        };
        let values = self.registers.window(arg_base, count);
        if values.len() != count {
            return Step::Slow;
        }
        let Some(result) = eval_pure_native(pure, values) else {
            return Step::Slow;
        };
        if self
            .registers
            .window(base + destination.index(), 1)
            .is_empty()
        {
            return Step::Slow;
        }
        // `CallNativeDirect` owns and clears its dedicated argument temporaries.
        self.registers.clear_arguments(arg_base, count);
        let slots = self.registers.tail_mut(base);
        match store::<GUARDED, _>(slots, destination, result) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// `CallNativeSite`: the site's arguments into its argument area, as the
    /// loads the compiler folded into it would, then the call as
    /// `CallNativeDirect` makes it, going on at the site's `after`. Whatever
    /// this loop leaves to the VM returns [`Step::Slow`], and the VM runs the
    /// whole site again from its first argument: filling an argument twice
    /// only copies the same local, literal or reference again.
    #[inline(never)]
    pub(super) fn call_native_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        site: NativeSiteId,
        destination: Reg,
    ) -> Step {
        let code = self.code;
        let function = code.function(position.frame.function);
        let Some(site) = function.native_sites.get(site.index()) else {
            return Step::Slow;
        };
        let Some(arguments) = function.native_arguments.get(site.argument_range()) else {
            return Step::Slow;
        };
        let base = position.frame.base();
        for (offset, &argument) in (0u16..).zip(arguments) {
            let register = Reg(site.args.0 + offset);
            let value = match argument {
                NativeArgument::InPlace => continue,
                NativeArgument::Local(local) => {
                    match self.registers.slot_at(base + local.index()) {
                        Some(Some(value)) => crate::fast::duplicate(&value.deref()),
                        // An undefined variable warns: the VM reads it.
                        _ => return Step::Slow,
                    }
                }
                NativeArgument::Null => Value::Null,
                NativeArgument::Bool(boolean) => Value::Bool(boolean),
                NativeArgument::Int(integer) => Value::Int(i64::from(integer)),
                NativeArgument::Constant(constant) => {
                    if self.site_constant(position, register, constant) {
                        continue;
                    }
                    return Step::Slow;
                }
                NativeArgument::Reference { path, .. } => {
                    match self.make_local_reference(position, register, path) {
                        Step::Done(_) => continue,
                        _ => return Step::Slow,
                    }
                }
            };
            self.registers.put_empty(base + register.index(), value);
        }
        match self.call_native_direct::<GUARDED>(
            position,
            site.function,
            (site.args, site.arguments),
            destination,
        ) {
            Step::Done(ip) if ip == position.ip => match site.branch {
                Some(branch) => match self.take_plain_truth(base + destination.index()) {
                    Some(truth) if truth == branch.when => Step::Done(branch.taken.index()),
                    Some(_) => Step::Done(branch.otherwise.index()),
                    None => Step::Done(site.after.index()),
                },
                None => Step::Done(site.after.index()),
            },
            step => step,
        }
    }

    /// A literal argument of a native site, out of the site's line so that
    /// sites of locals and small literals stay short.
    #[inline(never)]
    fn site_constant(&mut self, position: Position, register: Reg, constant: ConstId) -> bool {
        matches!(
            self.load_constant(position, register, constant),
            Step::Done(_)
        )
    }

    /// The truth value of a result that only decides a branch, taken out of
    /// its register: a scalar or a string, whose release runs nothing.
    /// Anything else stays for the `JumpIf`/`JumpIfNot` and its `Clear`.
    #[inline(always)]
    fn take_plain_truth(&mut self, slot: usize) -> Option<bool> {
        let truth = match self.registers.slot_at(slot)? {
            Some(Value::Bool(boolean)) => *boolean,
            Some(Value::Int(integer)) => *integer != 0,
            Some(Value::Null) => false,
            Some(value @ (Value::Float(_) | Value::String(_))) => phera_value::to_bool(value),
            _ => return None,
        };
        drop(self.registers.take_defined(slot));
        Some(truth)
    }

    /// `GuardedNativeSite`: the guard as the loop checks `GuardBuiltin`
    /// (going on at the general call when a namespaced function stands in
    /// for the built-in), then [`Self::call_native_site`].
    #[inline(never)]
    pub(crate) fn guarded_native_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        site: NativeSiteId,
        destination: Reg,
    ) -> Step {
        if !self
            .code
            .facts(position.frame.function)
            .builtin_bound(position.ip)
        {
            match self.builtin_guard(position) {
                Step::Done(next) if next == position.ip => {}
                step => return step,
            }
        }
        self.call_native_site::<GUARDED>(position, site, destination)
    }

    /// `CallNativeDirect` of a lean native function (see
    /// `calls::lean_natives`) on arguments its parameters take as they are.
    #[inline(never)]
    fn lean_direct(
        &mut self,
        position: Position,
        link: NativeLink,
        (arg_base, count): (usize, usize),
        destination: Reg,
    ) -> Step {
        if (link.lean.is_none() && !link.selects()) || !self.runs_lean() {
            return Step::Slow;
        }
        let values = self.registers.window(arg_base, count);
        if values.len() != count || !link.accepts(values) {
            return Step::Slow;
        }
        let body = match link.lean {
            Some(body) => body,
            None => match self.registry.sync_selector_at(link.id) {
                Some(phera_extension_api::Selector::Quiet(handler, _)) => {
                    return self
                        .quiet_function(position, destination, arg_base, count, None, handler)
                        .unwrap_or(Step::Slow);
                }
                Some(selector) => match selector.select(values) {
                    Some(SyncBody::Lean(body)) => body,
                    _ => return Step::Slow,
                },
                None => return Step::Slow,
            },
        };
        if self
            .registers
            .window(position.frame.base() + destination.index(), 1)
            .is_empty()
        {
            return Step::Slow;
        }
        self.run_lean(
            position,
            (body, link.id),
            (arg_base, count),
            None,
            destination,
        )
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
        let values = self.registers.window(call.base(), count);
        if values.len() != count
            || !accepts_lean_window(self.registry, *entry, values)
            || self
                .registers
                .window(position.frame.base() + destination.index(), 1)
                .is_empty()
        {
            return None;
        }
        let body = match entry.handler {
            NativeFn::Lean(body) => body,
            NativeFn::Async(_) => match self.registry.sync_selector_at(id)? {
                phera_extension_api::Selector::Quiet(handler, _) => {
                    return self.quiet_function(
                        position,
                        destination,
                        call.base(),
                        count,
                        Some(call.start()),
                        handler,
                    );
                }
                selector => match selector.select(values)? {
                    SyncBody::Lean(body) => body,
                    SyncBody::Full(_) => return None,
                },
            },
            _ => return None,
        };
        self.stack.pop_plain();
        Some(self.run_lean(
            position,
            (body, id),
            (call.base(), count),
            Some(call.start()),
            destination,
        ))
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
        let answer = match self.code.native_answer(id) {
            0 => {
                let answer = self
                    .registry
                    .function_at(id)
                    .map_or(1, |entry| prepared_answer(entry.name));
                self.code.set_native_answer(id, answer);
                answer
            }
            answer => answer,
        };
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
                let values = self.registers.window(call.base(), count);
                let result = if values.len() != count {
                    None
                } else {
                    match pure {
                        PreparedPure::Strlen => match values {
                            [Some(Value::String(string))] => {
                                Some(Value::Int(string.as_bytes().len() as i64))
                            }
                            [Some(Value::InternedStr(string))] => {
                                Some(Value::Int(string.as_bytes().len() as i64))
                            }
                            _ => None,
                        },
                        PreparedPure::Pure(pure) => eval_pure_native(pure, values),
                    }
                };
                if let Some(result) = result
                    && !self
                        .registers
                        .window(position.frame.base() + destination.index(), 1)
                        .is_empty()
                {
                    self.stack.pop_plain();
                    self.registers.truncate(call.start());
                    let slots = self.registers.tail_mut(position.frame.base());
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
            let [Some(needle_slot)] = self.registers.window(base + needle.index(), 1) else {
                return Step::Slow;
            };
            let needle_val = needle_slot.deref();
            match literal_contains(values, &needle_val, strict) {
                Some(found) => found,
                None => return Step::Slow,
            }
        };
        let slots = self.registers.tail_mut(base);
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
fn as_str_bytes(slot: &Option<Value>) -> Option<&[u8]> {
    match slot.as_ref()? {
        Value::InternedStr(s) => Some(s.as_bytes()),
        Value::String(s) => Some(s.as_bytes()),
        _ => None,
    }
}

#[inline(always)]
fn as_int(slot: &Option<Value>) -> Option<i64> {
    match slot.as_ref()? {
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

pub(crate) fn eval_pure_native(pure: PureNative, values: &[Option<Value>]) -> Option<Value> {
    match pure {
        PureNative::StrStartsWith => {
            let [h, n] = values else { return None };
            Some(Value::Bool(as_str_bytes(h)?.starts_with(as_str_bytes(n)?)))
        }
        PureNative::StrEndsWith => {
            let [h, n] = values else { return None };
            Some(Value::Bool(as_str_bytes(h)?.ends_with(as_str_bytes(n)?)))
        }
        PureNative::StrContains => {
            let [h, n] = values else { return None };
            Some(Value::Bool(
                find_bytes(as_str_bytes(h)?, as_str_bytes(n)?).is_some(),
            ))
        }
        PureNative::Strpos => {
            let (haystack, needle, offset) = match values {
                [h, n] => (as_str_bytes(h)?, as_str_bytes(n)?, 0i64),
                [h, n, o] => (as_str_bytes(h)?, as_str_bytes(n)?, as_int(o)?),
                _ => return None,
            };
            let start = contained_offset(haystack.len(), offset)?;
            Some(match find_bytes(&haystack[start..], needle) {
                Some(pos) => Value::Int((start + pos) as i64),
                None => Value::Bool(false),
            })
        }
        PureNative::Strrpos => {
            let (haystack, needle, offset) = match values {
                [h, n] => (as_str_bytes(h)?, as_str_bytes(n)?, 0i64),
                [h, n, o] => (as_str_bytes(h)?, as_str_bytes(n)?, as_int(o)?),
                _ => return None,
            };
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
        PureNative::Substr => {
            let (string, offset, length) = match values {
                [s, o] => (as_str_bytes(s)?, as_int(o)?, None),
                [s, o, l] => {
                    let len = match l.as_ref()? {
                        Value::Null => None,
                        Value::Int(n) => Some(*n),
                        _ => return None,
                    };
                    (as_str_bytes(s)?, as_int(o)?, len)
                }
                _ => return None,
            };
            let range = clamped_range(string.len(), offset, length);
            Some(Value::from(&string[range]))
        }
        PureNative::Trim => eval_trim(values, true, true),
        PureNative::Ltrim => eval_trim(values, true, false),
        PureNative::Rtrim => eval_trim(values, false, true),
        PureNative::InArray => in_array(values),
        PureNative::ArrayKeyExists => {
            let [Some(key), Some(Value::Array(array))] = values else {
                return None;
            };
            let found = match key {
                Value::Int(k) => array.get_int(*k).is_some(),
                Value::Bool(k) => array.get_int(i64::from(*k)).is_some(),
                Value::InternedStr(k) => array.contains_interned(k),
                Value::String(k) => array.get_str(k).is_some(),
                _ => return None,
            };
            Some(Value::Bool(found))
        }
        PureNative::Implode => {
            let [glue, Some(Value::Array(array))] = values else {
                return None;
            };
            let glue = as_str_bytes(glue)?;
            // Each piece is read once, into the result's own inline buffer
            // while it fits (see `StringBuilder`).
            let mut out = phera_value::StringBuilder::new();
            for (idx, value) in array.values().enumerate() {
                if idx > 0 {
                    out.push(glue);
                }
                match &*value.deref() {
                    Value::InternedStr(s) => out.push(s.as_bytes()),
                    Value::String(s) => out.push(s.as_bytes()),
                    Value::Int(n) => out.push_integer(*n),
                    Value::Bool(true) => out.push(b"1"),
                    Value::Bool(false) | Value::Null => {}
                    _ => return None,
                }
            }
            Some(Value::from(out))
        }
        PureNative::Explode => {
            // A limit of 0 is 1; a negative one (all but the last pieces)
            // is the general handler's.
            let (sep, subject, limit) = match values {
                [sep, subject] => (sep, subject, usize::MAX),
                [sep, subject, limit] => {
                    (sep, subject, usize::try_from(as_int(limit)?).ok()?.max(1))
                }
                _ => return None,
            };
            let sep = as_str_bytes(sep)?;
            let subject = as_str_bytes(subject)?;
            if sep.is_empty() {
                return None;
            }
            let mut array = PhpArray::new();
            let mut rest = subject;
            while array.len() + 1 < limit
                && let Some(pos) = find_bytes(rest, sep)
            {
                array.push(Value::from(&rest[..pos])).ok()?;
                rest = &rest[pos + sep.len()..];
            }
            array.push(Value::from(rest)).ok()?;
            Some(Value::Array(Rc::new(array)))
        }
        PureNative::StrReplace => {
            let [search, replace, subject] = values else {
                return None;
            };
            let search_bytes = as_str_bytes(search)?;
            let replace_bytes = as_str_bytes(replace)?;
            let subject_bytes = as_str_bytes(subject)?;
            if search_bytes.is_empty() {
                return subject.clone();
            }
            let Some(first) = find_bytes(subject_bytes, search_bytes) else {
                return subject.clone();
            };
            let mut out = Vec::with_capacity(subject_bytes.len());
            out.extend_from_slice(&subject_bytes[..first]);
            out.extend_from_slice(replace_bytes);
            let mut rest = &subject_bytes[first + search_bytes.len()..];
            while let Some(pos) = find_bytes(rest, search_bytes) {
                out.extend_from_slice(&rest[..pos]);
                out.extend_from_slice(replace_bytes);
                rest = &rest[pos + search_bytes.len()..];
            }
            out.extend_from_slice(rest);
            Some(Value::from(out))
        }
        PureNative::Ord => {
            let [s] = values else { return None };
            let bytes = as_str_bytes(s)?;
            // PHP 8.5 emits a deprecation for empty or multi-byte strings.
            if bytes.len() != 1 {
                return None;
            }
            Some(Value::Int(i64::from(bytes[0])))
        }
        PureNative::Chr => {
            let [n] = values else { return None };
            let codepoint = as_int(n)?;
            // PHP 8.5 emits a deprecation outside 0..=255.
            if !(0..=255).contains(&codepoint) {
                return None;
            }
            Some(Value::from(vec![codepoint as u8]))
        }
        // An int argument only: a float or numeric string is coerced, with
        // possible deprecations, by the general handler.
        PureNative::Dechex | PureNative::Decbin | PureNative::Decoct => {
            let [n] = values else { return None };
            let bits = match pure {
                PureNative::Dechex => 4,
                PureNative::Decoct => 3,
                _ => 1,
            };
            Some(Value::String(power_of_two_digits(as_int(n)? as u64, bits)))
        }
        PureNative::Abs => {
            let [v] = values else { return None };
            match v.as_ref()? {
                Value::Int(n) => match n.checked_abs() {
                    Some(abs) => Some(Value::Int(abs)),
                    None => Some(Value::Float(-(*n as f64))),
                },
                Value::Float(f) => Some(Value::Float(f.abs())),
                _ => None,
            }
        }
        PureNative::ArrayKeys => {
            let [Some(Value::Array(array))] = values else {
                return None;
            };
            if array.is_empty() {
                return Some(Value::empty_array());
            }
            Some(Value::from(PhpArray::from_values(
                array.keys().map(Value::from),
                array.len(),
            )))
        }
        PureNative::ArrayValues => {
            let [Some(Value::Array(array))] = values else {
                return None;
            };
            if array.is_empty() {
                return Some(Value::empty_array());
            }
            if array.is_list() && !array.values().any(Value::is_reference) {
                return Some(Value::Array(array.clone()));
            }
            let vals =
                PhpArray::from_values(array.values().map(|v| v.deref().clone()), array.len());
            Some(Value::Array(Rc::new(vals)))
        }
        PureNative::ArrayMerge => {
            let [Some(Value::Array(a)), Some(Value::Array(b))] = values else {
                return None;
            };
            let mut result = PhpArray::with_capacity(a.len() + b.len());
            for array in [a, b] {
                for (key, value) in array.iter() {
                    if value.is_reference() {
                        return None;
                    }
                    match key {
                        phera_value::ArrayKey::Int(_) => {
                            result.push(value.clone()).ok()?;
                        }
                        phera_value::ArrayKey::Interned(_) | phera_value::ArrayKey::String(_) => {
                            result.insert(key, value.clone());
                        }
                    }
                }
            }
            Some(Value::Array(Rc::new(result)))
        }
        PureNative::Strtoupper => {
            let [s] = values else { return None };
            let bytes = as_str_bytes(s)?;
            if !bytes.iter().any(u8::is_ascii_lowercase) {
                return s.clone();
            }
            Some(Value::from(bytes.to_ascii_uppercase()))
        }
        PureNative::Strtolower => {
            let [s] = values else { return None };
            let bytes = as_str_bytes(s)?;
            if !bytes.iter().any(u8::is_ascii_uppercase) {
                return s.clone();
            }
            Some(Value::from(bytes.to_ascii_lowercase()))
        }
        PureNative::Ucfirst | PureNative::Lcfirst => {
            let [s] = values else { return None };
            let bytes = as_str_bytes(s)?;
            let Some(&first) = bytes.first() else {
                return s.clone();
            };
            let changed = match pure {
                PureNative::Ucfirst => first.to_ascii_uppercase(),
                _ => first.to_ascii_lowercase(),
            };
            if changed == first {
                return s.clone();
            }
            let mut out = bytes.to_vec();
            out[0] = changed;
            Some(Value::from(out))
        }
        PureNative::Strrev => {
            let [s] = values else { return None };
            let mut out = as_str_bytes(s)?.to_vec();
            out.reverse();
            Some(Value::from(out))
        }
        PureNative::StrRepeat => {
            let [s, times] = values else { return None };
            let bytes = as_str_bytes(s)?;
            let times = usize::try_from(as_int(times)?).ok()?;
            // A negative count throws, and a long result is the general
            // handler's to allocate against the memory limit.
            let length = bytes.len().checked_mul(times)?;
            if length > MAX_PURE_REPEAT {
                return None;
            }
            Some(Value::from(repeat_bytes(bytes, times, length)))
        }
        PureNative::Strcasecmp => {
            let [left, right] = values else { return None };
            Some(compare_ignoring_case(
                as_str_bytes(left)?,
                as_str_bytes(right)?,
            ))
        }
        PureNative::IsNull
        | PureNative::IsBool
        | PureNative::IsInt
        | PureNative::IsFloat
        | PureNative::IsString
        | PureNative::IsArray => {
            let [Some(value)] = values else { return None };
            let is = match (pure, value) {
                (_, Value::Reference(_)) => return None,
                (PureNative::IsNull, Value::Null)
                | (PureNative::IsBool, Value::Bool(_))
                | (PureNative::IsInt, Value::Int(_))
                | (PureNative::IsFloat, Value::Float(_))
                | (PureNative::IsString, Value::String(_) | Value::InternedStr(_))
                | (PureNative::IsArray, Value::Array(_)) => true,
                _ => false,
            };
            Some(Value::Bool(is))
        }
        // An object is iterable when it is `Traversable`: the general
        // handler's question.
        PureNative::IsIterable => match values {
            [Some(Value::Array(_))] => Some(Value::Bool(true)),
            [Some(Value::Object(_) | Value::Reference(_))] => None,
            [Some(_)] => Some(Value::Bool(false)),
            _ => None,
        },
        PureNative::IsNumeric => {
            let [Some(value)] = values else { return None };
            let numeric = match value {
                Value::Int(_) | Value::Float(_) => true,
                Value::InternedStr(string) => phera_value::is_numeric(string.as_bytes()),
                Value::String(string) => phera_value::is_numeric(string.as_bytes()),
                Value::Reference(_) => return None,
                _ => false,
            };
            Some(Value::Bool(numeric))
        }
        PureNative::ArrayFirst | PureNative::ArrayLast => {
            let [Some(Value::Array(array))] = values else {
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
            let [Some(Value::Array(array))] = values else {
                return None;
            };
            let end = match pure {
                PureNative::ArrayKeyFirst => array.first(),
                _ => array.last(),
            };
            Some(end.map_or(Value::Null, |(key, _)| Value::from(key)))
        }
    }
}

/// Exact argument types are already known. Loose comparisons involving an
/// object or two arrays can invoke PHP code, so leave those pairs to the
/// general handler. Search in order so an earlier match wins over a later
/// comparison that could run PHP code or raise an error.
#[inline(never)]
fn in_array(values: &[Option<Value>]) -> Option<Value> {
    let (needle, haystack, strict) = match values {
        [Some(needle), Some(Value::Array(haystack))] => (needle, haystack, false),
        [
            Some(needle),
            Some(Value::Array(haystack)),
            Some(Value::Bool(strict)),
        ] => (needle, haystack, *strict),
        _ => return None,
    };
    if needle.is_reference() || (!strict && needle.is_object()) {
        return None;
    }
    let needle_bytes = needle.as_str_bytes();
    for candidate in haystack.values() {
        let candidate = candidate.try_deref().ok()?;
        let equal = if let (Some(left), Some(right)) = (needle_bytes, candidate.as_str_bytes()) {
            left == right
                || (!strict
                    && left.first().is_some_and(|byte| *byte <= b'9')
                    && right.first().is_some_and(|byte| *byte <= b'9')
                    && phera_value::smart_strcmp(left, right) == 0)
        } else if strict {
            matches!(
                phera_value::strict_equals(needle, &candidate, &mut NoDiagnostics).ok()?,
                Value::Bool(true)
            )
        } else {
            if candidate.is_object()
                || matches!((needle, &*candidate), (Value::Array(_), Value::Array(_)))
            {
                return None;
            }
            matches!(
                phera_value::loose_equals(needle, &candidate, &mut NoDiagnostics).ok()?,
                Value::Bool(true)
            )
        };
        if equal {
            return Some(Value::Bool(true));
        }
    }
    Some(Value::Bool(false))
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

fn eval_trim(values: &[Option<Value>], left: bool, right: bool) -> Option<Value> {
    let (original_val, chars) = match values {
        [s] => (s.as_ref()?, DEFAULT_TRIM_BYTES),
        [s, c] => {
            let chars = as_str_bytes(c)?;
            // Ranges like `"a..z"` or invalid `..` warnings fall back.
            if chars.windows(2).any(|w| w == b"..") {
                return None;
            }
            (s.as_ref()?, chars)
        }
        _ => return None,
    };
    let original = match original_val {
        Value::InternedStr(s) => s.as_bytes(),
        Value::String(s) => s.as_bytes(),
        _ => return None,
    };
    let mut trimmed = original;
    if left {
        let start = trimmed
            .iter()
            .position(|b| !chars.contains(b))
            .unwrap_or(trimmed.len());
        trimmed = &trimmed[start..];
    }
    if right {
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
