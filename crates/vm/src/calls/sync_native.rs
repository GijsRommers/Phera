//! Exact positional arguments let a native call stay in the synchronous batch.
//!
//! ```php
//! abs(-12);       // the supplied int already matches int|float
//! abs('-12');     // the argument parser applies the calling file's coercion rules
//! ```

use phera_bytecode::{Instruction, Reg, SymbolId, TypeMask};
use phera_extension_api::{
    FunctionEntry, NativeError, NativeFn, NativeId, Param, ParamType, PropertyViewRequest,
    Selector, SyncBody,
};
use phera_value::Value;

use super::call_state::CallTarget;
use super::callback_binding::ArgumentBinding;
use super::execution_loop::BatchExit;
use super::native_loop_starts::LoopBuiltin;
use super::native_signature::{exact_types, native_type, takes_as_it_is, takes_object};
use super::pending::LinkedFunction;
use super::prepared_call::PreparedCall;
use crate::Vm;

/// Pure, side-effect-free built-ins that the interpreter loop can answer
/// inline on exact-typed arguments without exiting to `Vm::execute`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PureNative {
    StrStartsWith,
    StrEndsWith,
    StrContains,
    Strpos,
    Strrpos,
    Substr,
    Trim,
    Ltrim,
    Rtrim,
    InArray,
    ArrayKeyExists,
    Implode,
    Explode,
    StrReplace,
    Ord,
    Chr,
    Abs,
    ArrayKeys,
    ArrayValues,
    ArrayMerge,
    Strtoupper,
    Dechex,
    Decbin,
    Decoct,
    IsNull,
    IsBool,
    IsInt,
    IsFloat,
    IsString,
    IsArray,
    IsIterable,
    Strtolower,
    Ucfirst,
    Lcfirst,
    Strrev,
    StrRepeat,
    Strcasecmp,
    ArrayFirst,
    ArrayLast,
    ArrayKeyFirst,
    ArrayKeyLast,
    IsNumeric,
}

impl PureNative {
    /// Every pure built-in, in declaration order: `ALL[n] as u8 == n`.
    const ALL: [Self; 42] = [
        Self::StrStartsWith,
        Self::StrEndsWith,
        Self::StrContains,
        Self::Strpos,
        Self::Strrpos,
        Self::Substr,
        Self::Trim,
        Self::Ltrim,
        Self::Rtrim,
        Self::InArray,
        Self::ArrayKeyExists,
        Self::Implode,
        Self::Explode,
        Self::StrReplace,
        Self::Ord,
        Self::Chr,
        Self::Abs,
        Self::ArrayKeys,
        Self::ArrayValues,
        Self::ArrayMerge,
        Self::Strtoupper,
        Self::Dechex,
        Self::Decbin,
        Self::Decoct,
        Self::IsNull,
        Self::IsBool,
        Self::IsInt,
        Self::IsFloat,
        Self::IsString,
        Self::IsArray,
        Self::IsIterable,
        Self::Strtolower,
        Self::Ucfirst,
        Self::Lcfirst,
        Self::Strrev,
        Self::StrRepeat,
        Self::Strcasecmp,
        Self::ArrayFirst,
        Self::ArrayLast,
        Self::ArrayKeyFirst,
        Self::ArrayKeyLast,
        Self::IsNumeric,
    ];

    /// The pure built-in whose discriminant is `index`.
    pub(crate) fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    pub(crate) fn for_name(name: &str) -> Option<Self> {
        Some(match name {
            "str_starts_with" => Self::StrStartsWith,
            "str_ends_with" => Self::StrEndsWith,
            "str_contains" => Self::StrContains,
            "strpos" => Self::Strpos,
            "strrpos" => Self::Strrpos,
            "substr" => Self::Substr,
            "trim" => Self::Trim,
            "ltrim" => Self::Ltrim,
            "rtrim" | "chop" => Self::Rtrim,
            "in_array" => Self::InArray,
            "array_key_exists" | "key_exists" => Self::ArrayKeyExists,
            "implode" | "join" => Self::Implode,
            "explode" => Self::Explode,
            "str_replace" => Self::StrReplace,
            "ord" => Self::Ord,
            "chr" => Self::Chr,
            "abs" => Self::Abs,
            "array_keys" => Self::ArrayKeys,
            "array_values" => Self::ArrayValues,
            "array_merge" => Self::ArrayMerge,
            "strtoupper" => Self::Strtoupper,
            "dechex" => Self::Dechex,
            "decbin" => Self::Decbin,
            "decoct" => Self::Decoct,
            "is_null" => Self::IsNull,
            "is_bool" => Self::IsBool,
            "is_int" | "is_integer" | "is_long" => Self::IsInt,
            "is_float" | "is_double" => Self::IsFloat,
            "is_string" => Self::IsString,
            "is_array" => Self::IsArray,
            "is_iterable" => Self::IsIterable,
            "is_numeric" => Self::IsNumeric,
            "strtolower" => Self::Strtolower,
            "ucfirst" => Self::Ucfirst,
            "lcfirst" => Self::Lcfirst,
            "strrev" => Self::Strrev,
            "str_repeat" => Self::StrRepeat,
            "strcasecmp" => Self::Strcasecmp,
            "array_first" => Self::ArrayFirst,
            "array_last" => Self::ArrayLast,
            "array_key_first" => Self::ArrayKeyFirst,
            "array_key_last" => Self::ArrayKeyLast,
            _ => return None,
        })
    }
}

/// The registry signature reduced to the checks needed by a positional call,
/// with the lean entry point in the same cell. The native name is only
/// needed when publishing diagnostics or entering the general VM.
#[derive(Clone, Copy)]
pub(crate) struct NativeLink {
    /// The function's number in the registry.
    pub(crate) id: NativeId,
    masks: [TypeMask; 4],
    /// Bit `n` for a call with `n` arguments, at most four.
    counts: u8,
    /// [`Self::IN_PLACE`] and [`Self::CLASSES`].
    traits: u8,
    /// The low four bits mark parameters passed by reference. Higher bits
    /// describe dispatch so the link including its handler fits in 32 bytes.
    flags: u8,
    pub(crate) lean: Option<LeanBody>,
    pub(crate) pure: Option<PureNative>,
}

/// The body the interpreter loop runs for a lean native function, chosen
/// when the call is linked: one that reads the argument registers as they
/// are, or one that takes the arguments as a slice of values.
#[derive(Clone, Copy)]
pub(crate) enum LeanBody {
    Slice(phera_extension_api::LeanFn),
    Window(phera_extension_api::WindowFn),
}

impl LeanBody {
    /// The body for `id` whose plain body is `body`: its register-window
    /// body, when the function has one.
    #[inline]
    pub(crate) fn of(
        registry: &phera_extension_api::Registry,
        id: NativeId,
        body: phera_extension_api::LeanFn,
    ) -> Self {
        match registry.window_body(id) {
            Some(window) => Self::Window(window),
            None => Self::Slice(body),
        }
    }
}

impl NativeLink {
    /// The interpreter loops can run the function without the VM, at least
    /// for some arguments: any other call goes to the VM untried.
    const IN_PLACE: u8 = 1;
    /// A parameter takes objects of a class, which `masks` does not tell.
    const CLASSES: u8 = 1 << 1;

    const SELECT: u8 = 1 << 4;
    const OBJECT_HANDLER: u8 = 1 << 5;
    // Two spare bits hold the longest exact (string, int, int) prefix.
    // Zero disables the borrowed handler for every arity.
    const STRING_ARITY_SHIFT: u32 = 6;

    /// The link of `array_map`, which is not in the registry and so has no
    /// number. It accepts no arguments for a synchronous body: a direct call
    /// runs as a native loop, or is prepared as any other.
    pub(crate) const ARRAY_MAP: Self = Self::looping(NativeId::NONE, 2, 4);

    /// The link of a built-in that calls back and has no synchronous body,
    /// as `array_reduce`: a direct call runs as a native loop too.
    fn of_loop(entry: &FunctionEntry) -> Option<Self> {
        if !LoopBuiltin::takes_direct_calls(entry.name) {
            return None;
        }
        let min = u8::try_from(entry.min_args()).ok()?;
        Some(Self::looping(
            entry.id,
            min,
            entry.params.len().min(4) as u8,
        ))
    }

    const fn looping(id: NativeId, min: u8, max: u8) -> Self {
        Self {
            id,
            masks: [TypeMask(0); 4],
            counts: (2 << max) - (1 << min),
            traits: 0,
            flags: 0,
            lean: None,
            pure: None,
        }
    }

    /// Whether this is [`Self::ARRAY_MAP`]: every other link has a number.
    #[inline(always)]
    pub(crate) fn is_array_map(&self) -> bool {
        self.id == NativeId::NONE
    }

    #[inline(always)]
    pub(crate) fn accepts_string_window(&self, count: usize) -> bool {
        count != 0 && count <= usize::from(self.flags >> Self::STRING_ARITY_SHIFT)
    }

    #[inline(always)]
    pub(crate) fn accepts_string_output(&self) -> bool {
        self.takes(3)
            && self.flags & 7 == 4
            && self.masks[0].intersects(TypeMask::STRING)
            && self.masks[1].intersects(TypeMask::STRING)
            && matches!(self.lean, Some(LeanBody::Window(_)))
    }

    #[inline(always)]
    pub(crate) fn selects(&self) -> bool {
        self.flags & Self::SELECT != 0
    }

    pub(crate) fn new(
        entry: FunctionEntry,
        registry: &phera_extension_api::Registry,
    ) -> Option<Self> {
        let mut flags = 0;
        let pure = PureNative::for_name(entry.name);
        let mut in_place = pure.is_some();
        let lean = match entry.handler {
            NativeFn::Sync(_) => {
                in_place |= matches!(
                    registry.sync_selector(entry.name),
                    Some(Selector::Quiet(..))
                );
                None
            }
            NativeFn::Lean(body) => {
                in_place = true;
                Some(LeanBody::of(registry, entry.id, body))
            }
            NativeFn::DeprecatedSync(_) | NativeFn::DeprecatedAsync(_) => return None,
            NativeFn::Async(_) => {
                let selector = registry.sync_selector(entry.name)?;
                in_place |= !matches!(selector, Selector::Full(_));
                flags |= Self::SELECT;
                None
            }
        };
        let classes =
            (entry.params.iter()).any(|parameter| matches!(parameter.ty, ParamType::Class(_)));
        if registry.object_handler(entry.name).is_some() {
            flags |= Self::OBJECT_HANDLER;
        }
        if entry.id == NativeId::NONE {
            return None;
        }
        let mut masks = [TypeMask::default(); 4];
        // A sync handler or selector can validate a positional window containing
        // variadic arguments when they are not taken by reference. The
        // signature still rejects references and coercions.
        let last = entry.params.last();
        let variadic = last.filter(|parameter| parameter.variadic && !parameter.by_ref);
        for (index, mask) in masks.iter_mut().enumerate() {
            let Some(parameter) = entry.params.get(index).or(variadic) else {
                break;
            };
            let mut parameter = *parameter;
            parameter.variadic &= variadic.is_none();
            if parameter.by_ref
                && !parameter.variadic
                && matches!(parameter.ty, ParamType::Mixed | ParamType::Untyped)
            {
                flags |= 1 << index;
            }
            *mask = exact_types(&parameter);
        }
        if lean.is_some() && registry.string_window_body(entry.id).is_some() {
            let arity = [TypeMask::STRING, TypeMask::INT, TypeMask::INT]
                .into_iter()
                .zip(masks)
                .take_while(|(kind, mask)| mask.intersects(*kind))
                .count();
            flags |= (arity as u8) << Self::STRING_ARITY_SHIFT;
        }
        let most = if variadic.is_some() {
            masks.len()
        } else {
            entry.params.len().min(masks.len())
        };
        let counts = (entry.min_args()..=most).fold(0, |counts, count| counts | 1 << count);
        Some(Self {
            id: entry.id,
            masks,
            counts,
            traits: (in_place as u8 * Self::IN_PLACE) | (classes as u8 * Self::CLASSES),
            flags,
            lean,
            pure,
        })
    }

    /// Whether the interpreter loops may try a call with `count` arguments.
    #[inline(always)]
    pub(crate) fn runs_in_place(&self, count: usize) -> bool {
        self.traits & Self::IN_PLACE != 0 && self.takes(count)
    }

    /// Whether `count` arguments are in the range this link takes.
    #[inline(always)]
    pub(crate) fn takes(&self, count: usize) -> bool {
        count <= self.masks.len() && self.counts >> count & 1 != 0
    }

    #[inline(always)]
    pub(crate) fn accepts(&self, values: &[Option<Value>]) -> bool {
        self.accepts_slots(values.iter().zip(self.masks), values.first())
    }

    /// The same checks on borrowed slots, one per argument: a counted AOT
    /// word's heap cell, or a scalar temporary, without exporting a copy
    /// of each argument.
    #[inline(always)]
    pub(crate) fn accepts_borrowed(&self, values: &[&Option<Value>]) -> bool {
        self.accepts_slots(
            values.iter().copied().zip(self.masks),
            values.first().copied(),
        )
    }

    /// Whether argument `index` can be this value, by value.
    pub(crate) fn accepts_at(&self, index: usize, value: &Option<Value>) -> bool {
        match value {
            Some(Value::Object(_)) if index == 0 && self.flags & Self::OBJECT_HANDLER != 0 => false,
            Some(value) => self.masks[index].intersects(native_type(value)),
            None => false,
        }
    }

    #[inline(always)]
    fn accepts_slots<'a>(
        &self,
        slots: impl Iterator<Item = (&'a Option<Value>, TypeMask)>,
        first: Option<&'a Option<Value>>,
    ) -> bool {
        slots.enumerate().all(|(index, (slot, mask))| match slot {
            // The binder's own check: a variable being modified cannot
            // be passed.
            Some(Value::Reference(cell)) => {
                self.flags & (1 << index) != 0 && cell.try_borrow_mut().is_ok()
            }
            Some(value) => mask.intersects(native_type(value)),
            None => false,
        }) && (self.flags & Self::OBJECT_HANDLER == 0
            || !matches!(first, Some(Some(Value::Object(_)))))
    }

    /// [`NativeLink::accepts`] with an object of the class that a parameter
    /// names, `mysqli_num_rows($result)`.
    #[inline(never)]
    pub(crate) fn accepts_objects(
        &self,
        registry: &phera_extension_api::Registry,
        values: &[Option<Value>],
    ) -> bool {
        if self.traits & Self::CLASSES == 0 || self.flags & Self::OBJECT_HANDLER != 0 {
            return false;
        }
        let Some(entry) = registry.function_at(self.id) else {
            return false;
        };
        // An array in a variable, or one of several classes in a row, needs
        // the declared parameters.
        values.iter().enumerate().all(|(index, slot)| {
            slot.as_ref().is_some_and(|value| {
                self.masks[index].intersects(native_type(value))
                    || entry
                        .params
                        .get(index)
                        .is_some_and(|parameter| takes_object(parameter, value))
            })
        }) || accepts_lean_window(registry, *entry, values)
    }

    /// The synchronous body for these arguments, and the function's name.
    #[inline]
    pub(crate) fn select_body(
        &self,
        registry: &phera_extension_api::Registry,
        values: &[Option<Value>],
    ) -> Option<(SyncBody, &'static str)> {
        let entry = registry.function_at(self.id)?;
        let body = if self.selects() {
            registry.sync_selector_at(self.id)?.select(values)?
        } else {
            entry.handler.sync_body()?
        };
        Some((body, entry.name))
    }
}

impl Vm {
    /// The compiler put positional arguments in a contiguous part of the
    /// caller frame. `$x = f(...)` writes `$x` itself, whose old value PHP
    /// releases after the arguments: where that shows, it waits for them.
    #[inline(never)]
    pub(crate) fn call_native_direct(
        &mut self,
        symbol: SymbolId,
        args: Reg,
        count: u16,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        if !self.object_ids.has_due() {
            return self.run_native_direct(symbol, args, count, destination);
        }
        let target = self
            .call_stack
            .current()
            .map(|frame| frame.base() + destination.index());
        let replaced = target.and_then(|target| self.registers.take_defined(target));
        let done = self.run_native_direct(symbol, args, count, destination);
        // Nothing is written yet by a call that failed, whose callbacks are
        // still to run, or whose warning goes to a handler first.
        if let (Some(target), Some(value)) = (target, replaced)
            && matches!(self.registers.stored_at(target), Some(None))
        {
            self.registers.put(target, value);
        }
        done
    }

    #[inline(always)]
    fn run_native_direct(
        &mut self,
        symbol: SymbolId,
        args: Reg,
        count: u16,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let frame = *self
            .call_stack
            .current()
            .ok_or_else(|| internal_error!("native call frame"))?;
        let base = frame.base() + args.index();
        let count = usize::from(count);
        let cache = self.code.cache(frame.function);
        let link = cache.direct_native(symbol.index());
        if let Some(link) = link
            && link.takes(count)
            && let Some((handler, name)) = self.registers.with_arguments(base, count, |values| {
                if values.len() != count
                    || !link.accepts(values) && !link.accepts_objects(&self.registry, values)
                {
                    return None;
                }
                link.select_body(&self.registry, values)
            })
        {
            if count == 1 {
                let argument = self.registers.take(base);
                return self.invoke_sync_function(
                    name,
                    handler,
                    std::slice::from_ref(&argument),
                    destination,
                    ArgumentBinding::Caller,
                );
            }
            let mut arguments = [const { Value::Null }; 4];
            for (offset, argument) in arguments[..count].iter_mut().enumerate() {
                *argument = self.registers.take(base + offset);
            }
            return self.invoke_sync_function(
                name,
                handler,
                &arguments[..count],
                destination,
                ArgumentBinding::Caller,
            );
        }
        self.call_native_direct_fallback(symbol, base, count, destination)
    }

    fn link_direct_native(&self, target: &CallTarget) -> Option<NativeLink> {
        match *target {
            CallTarget::Native(id) => {
                let entry = self.registry.function_at(id)?;
                NativeLink::new(*entry, &self.registry).or_else(|| NativeLink::of_loop(entry))
            }
            CallTarget::Intrinsic(crate::intrinsics::Intrinsic::ArrayMap) => {
                Some(NativeLink::ARRAY_MAP)
            }
            _ => None,
        }
    }

    /// Link once, then preserve binding and coercion for arguments that need them.
    #[cold]
    fn call_native_direct_fallback(
        &mut self,
        symbol: SymbolId,
        base: usize,
        count: usize,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let LinkedFunction::Other(callee) = self.linked_function(symbol)? else {
            return Err(internal_error!("direct native target"));
        };
        if let Some(frame) = self.call_stack.current() {
            let cache = self.code.cache(frame.function);
            cache.link_native(symbol.index(), || self.link_direct_native(&callee.target));
        }
        self.prepare_call(callee)?;
        for offset in 0..count {
            let argument = self.registers.take(base + offset);
            self.store_sent_value(offset, argument)?;
        }
        let result = self.call_native(destination);
        if let Err(error) = &result
            && crate::autoload::ClassMiss::is(error)
        {
            self.unprepare_direct_call();
        }
        result
    }

    /// After a class miss in `CallNativeDirect`, which the interpreter runs
    /// again once the class is loaded (see `calls::native_retries`): its
    /// arguments go back to the caller's registers it reads them from.
    /// Nothing for any other instruction.
    #[cold]
    #[inline(never)]
    fn return_direct_arguments(&mut self, arguments: &[Value]) {
        let Some(frame) = self.current() else {
            return;
        };
        let instruction = frame
            .function()
            .instructions
            .get(frame.ip().wrapping_sub(1));
        let Some(Instruction::CallNativeDirect { args, .. }) = instruction.copied() else {
            return;
        };
        let base = frame.base() + args.index();
        for (offset, argument) in arguments.iter().enumerate() {
            self.registers.put(base + offset, argument.clone());
        }
    }

    /// The same when the direct call went through a prepared call:
    /// `call_native` put that call back, but `CallNativeDirect` prepares its
    /// own when it runs again, so the prepared call goes (its arguments are
    /// back in the caller's registers already).
    #[cold]
    #[inline(never)]
    fn unprepare_direct_call(&mut self) {
        if let Ok((call, _)) = self.call_stack.pop_call() {
            self.registers.truncate(call.start());
        }
    }

    /// `spl_object_id($object)` and `spl_object_hash($object)`: the object's
    /// id, as a number or as text, with nothing else to do (a lazy object
    /// stays uninitialized). Any other shape goes to the general intrinsic.
    #[inline(never)]
    fn object_id_call(
        &mut self,
        function: crate::class_intrinsics::ClassFunction,
        call: crate::calls::prepared_call::PreparedCall,
        destination: Reg,
    ) -> Option<BatchExit> {
        let plain = call.is_plain()
            && call.sent == 1
            && self.call_stack.top_callee().is_some()
            && self
                .call_stack
                .top_named()
                .is_none_or(crate::calls::prepared_call::NamedArguments::is_empty);
        let answer = match self.registers.stored_at(call.base()) {
            Some(argument @ Some(Value::Object(_))) if plain => self
                .classes
                .plain_class_answer(function, std::slice::from_ref(argument)),
            _ => None,
        };
        let Some(answer) = answer else {
            return Some(BatchExit::NativeCall(destination));
        };
        if self.call_stack.pop_call().is_err() {
            return Some(BatchExit::NativeCall(destination));
        }
        self.registers.truncate(call.start());
        self.set(destination, answer);
        None
    }

    /// Unhandled shapes keep their window intact for the ordinary native binder.
    #[inline(never)]
    pub(crate) fn call_native(
        &mut self,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let call = *self.call_stack.top_call()?;
        let Some(callee) = self.call_stack.top_callee() else {
            return Ok(Some(BatchExit::NativeCall(destination)));
        };
        let CallTarget::Native(id) = callee.target else {
            return match callee.target {
                CallTarget::Method { .. } => self.call_sync_native_method(call, destination),
                // Its callbacks run on the frame stack (`calls::native_loops`).
                CallTarget::Intrinsic(crate::intrinsics::Intrinsic::ArrayMap) => {
                    match self.start_native_loop(destination, LoopBuiltin::Map)? {
                        Some(exit) => Ok(exit),
                        None => Ok(Some(BatchExit::NativeCall(destination))),
                    }
                }
                CallTarget::Intrinsic(
                    intrinsic @ (crate::intrinsics::Intrinsic::CallUserFunc
                    | crate::intrinsics::Intrinsic::CallUserFuncArray),
                ) => {
                    let spread =
                        matches!(intrinsic, crate::intrinsics::Intrinsic::CallUserFuncArray);
                    match self.start_forwarded_call(destination, spread)? {
                        Some(exit) => Ok(exit),
                        None => Ok(Some(BatchExit::NativeCall(destination))),
                    }
                }
                CallTarget::Intrinsic(crate::intrinsics::Intrinsic::FunctionExists) => {
                    Ok(self.function_exists_call(call, destination))
                }
                CallTarget::Intrinsic(crate::intrinsics::Intrinsic::IsCallable) => {
                    self.is_callable_call(call, destination)
                }
                CallTarget::Intrinsic(crate::intrinsics::Intrinsic::Class(function)) => {
                    Ok(match function {
                        crate::class_intrinsics::ClassFunction::ObjectId
                        | crate::class_intrinsics::ClassFunction::ObjectHash => {
                            self.object_id_call(function, call, destination)
                        }
                        crate::class_intrinsics::ClassFunction::ClassExists => self
                            .class_query_call(
                                crate::class_queries::ExistsKind::Class,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::InterfaceExists => self
                            .class_query_call(
                                crate::class_queries::ExistsKind::Interface,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::TraitExists => self
                            .class_query_call(
                                crate::class_queries::ExistsKind::Trait,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::EnumExists => self
                            .class_query_call(
                                crate::class_queries::ExistsKind::Enum,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::IsA => self.relation_query_call(
                            crate::class_relation_queries::RelationQuery::IsA,
                            call,
                            destination,
                        ),
                        crate::class_intrinsics::ClassFunction::IsSubclassOf => self
                            .relation_query_call(
                                crate::class_relation_queries::RelationQuery::IsSubclassOf,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::MethodExists => self
                            .member_query_call(
                                crate::class_member_queries::MemberQuery::Method,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::PropertyExists => self
                            .member_query_call(
                                crate::class_member_queries::MemberQuery::Property,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::GetClass => self.class_name_call(
                            crate::class_queries::ClassNameQuery::GetClass,
                            call,
                            destination,
                        ),
                        crate::class_intrinsics::ClassFunction::GetParentClass => self
                            .class_name_call(
                                crate::class_queries::ClassNameQuery::GetParentClass,
                                call,
                                destination,
                            ),
                        crate::class_intrinsics::ClassFunction::ClassParents
                        | crate::class_intrinsics::ClassFunction::ClassImplements
                        | crate::class_intrinsics::ClassFunction::ClassUses => {
                            self.class_answer_call(function, call, destination)
                        }
                        crate::class_intrinsics::ClassFunction::GetObjectVars => {
                            self.object_vars_call(call, destination)
                        }
                        _ => Some(BatchExit::NativeCall(destination)),
                    })
                }
                CallTarget::Intrinsic(intrinsic) => {
                    self.intrinsic_call(intrinsic, call, destination)
                }
                _ => Ok(Some(BatchExit::NativeCall(destination))),
            };
        };
        let entry = self.native_entry(id)?;
        let binding = callee.argument_binding;
        let count = call.sent as usize;
        let handler = match self.sync_window_handler(entry, &call) {
            Some(handler)
                if self
                    .call_stack
                    .top_named()
                    .is_none_or(|named| named.next.is_none()) =>
            {
                handler
            }
            _ => return self.call_waiting_native(entry, destination),
        };

        // Option<Value> also represents an undefined register. Move the values
        // to the reusable native buffer so the handler can borrow the whole VM.
        let mut arguments = self.call_stack.native_arguments();
        arguments.reserve(count);
        for i in 0..count {
            if let Some(value) = self.registers.take_defined(call.base() + i) {
                arguments.push(value);
            }
        }
        let record = self.call_stack.pop_call()?;
        self.registers.truncate(call.start());

        let result =
            self.invoke_sync_function(entry.name, handler, &arguments, destination, binding);
        // The interpreter runs the `Call` again once the class is loaded
        // (see `calls::native_retries`).
        if let Err(error) = &result
            && crate::autoload::ClassMiss::is(error)
        {
            // A function's window keeps nothing below its first register.
            self.restore_native_call(record, [None, None], &arguments);
        }
        self.call_stack.recycle_native_arguments(arguments);
        result
    }

    /// A native function's call that cannot run in the batch: one whose
    /// callbacks run on the frame stack starts here, any other leaves the
    /// batch for the general native call.
    #[inline(never)]
    fn call_waiting_native(
        &mut self,
        entry: FunctionEntry,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        if matches!(entry.handler, NativeFn::Sync(_)) {
            return Ok(Some(BatchExit::NativeCall(destination)));
        }
        if self.quiet_function_call(entry, destination)? {
            return Ok(None);
        }
        // Their callbacks run on the frame stack (`calls::native_loops`).
        if let Some(builtin) = LoopBuiltin::of(entry.name)
            && let Some(exit) = self.start_native_loop(destination, builtin)?
        {
            return Ok(exit);
        }
        // So do an extension's that come as a `CallbackLoop`
        // (`calls::native_extension_loops`).
        if let Some(exit) = self.start_extension_loop(destination, entry)? {
            return Ok(exit);
        }
        Ok(Some(BatchExit::NativeCall(destination)))
    }

    /// The synchronous body that runs a positional native call as its
    /// arguments are, without the general binder: the function's own
    /// handler, or the one an asynchronous function selects for the shape
    /// of these arguments (`implode(',', $strings)` joins no objects, so it
    /// needs no `__toString`). `None` when an argument needs binding.
    #[inline]
    pub(crate) fn sync_window_handler(
        &self,
        entry: FunctionEntry,
        call: &PreparedCall,
    ) -> Option<SyncBody> {
        // An asynchronous function without a selector is decided before its
        // arguments are looked at.
        let select = match entry.handler {
            NativeFn::Sync(_) | NativeFn::Lean(_) => None,
            NativeFn::Async(_) => Some(self.registry.sync_selector_at(entry.id)?),
            NativeFn::DeprecatedSync(_) | NativeFn::DeprecatedAsync(_) => return None,
        };
        let count = call.sent as usize;
        if !call.is_plain() || !self.accepts_native_window(entry, call.base(), count) {
            return None;
        }
        match select {
            None => entry.handler.sync_body(),
            Some(select) => self
                .registers
                .with_arguments(call.base(), count, |values| select.select(values)),
        }
    }

    /// Whether the arguments in the window are what the parameters take as
    /// they are, so that binding them would change nothing and raise
    /// nothing.
    #[inline]
    fn accepts_native_window(&self, entry: FunctionEntry, base: usize, count: usize) -> bool {
        self.registers.with_arguments(base, count, |slots| {
            slots.len() == count && accepts_lean_window(&self.registry, entry, slots)
        })
    }

    pub(crate) fn invoke_sync_function(
        &mut self,
        name: &'static str,
        handler: SyncBody,
        arguments: &[Value],
        destination: Reg,
        binding: ArgumentBinding,
    ) -> Result<Option<BatchExit>, NativeError> {
        self.invoke_sync_with(name, arguments, destination, binding, |vm, arguments| {
            handler.call(vm, arguments)
        })
    }

    /// [`Vm::invoke_sync_function`] for a body given as a closure: the
    /// function's own, or the replay of a lean call the interpreter loop
    /// ran (see `calls::lean_natives`), so that both publish the same way.
    #[inline(always)]
    pub(crate) fn invoke_sync_with(
        &mut self,
        name: &'static str,
        arguments: &[Value],
        destination: Reg,
        binding: ArgumentBinding,
        body: impl FnOnce(&mut Vm, &[Value]) -> phera_extension_api::NativeResult,
    ) -> Result<Option<BatchExit>, NativeError> {
        let previous_class = self.native_called_class.take();
        let previous_view = self.native_view_depth.replace(self.call_stack.depth());
        let pending = self.error_handlers.pending.len();
        let result = body(self, arguments);
        self.native_view_depth = previous_view;
        self.native_called_class = previous_class;
        if pending != self.error_handlers.pending.len() {
            if binding.has_native_frame() {
                self.attach_native_diagnostics(pending, name, arguments);
            }
            if let Ok(value) = result {
                if self.output_writer.buffers.pending.is_some() {
                    self.output_writer.chunk_caller = Some(name);
                }
                self.store_result(destination, value);
                return Ok(None);
            }
        }
        match result {
            Ok(value) => {
                if self.output_writer.buffers.pending.is_some() {
                    self.output_writer.chunk_caller = Some(name);
                }
                if let Some(frame) = self.call_stack.current()
                    && frame.base() + destination.index() < self.registers.len()
                {
                    self.registers
                        .put_fast(frame.base() + destination.index(), value);
                }
                Ok(None)
            }
            Err(error) => {
                self.finish_sync_function_error(name, arguments, destination, error, binding)
            }
        }
    }

    /// A synchronous handler cannot run PHP before its queued warnings are published.
    #[cold]
    pub(crate) fn attach_native_diagnostics(
        &mut self,
        start: usize,
        name: &str,
        arguments: &[Value],
    ) {
        let trace = self.native_function_trace(name, arguments);
        self.attach_native_trace(start, trace);
    }

    #[cold]
    fn finish_sync_function_error(
        &mut self,
        name: &str,
        arguments: &[Value],
        destination: Reg,
        error: NativeError,
        binding: ArgumentBinding,
    ) -> Result<Option<BatchExit>, NativeError> {
        if crate::autoload::ClassMiss::is(&error) {
            self.return_direct_arguments(arguments);
        }
        if binding.has_native_frame() {
            self.record_native_failure(
                &error,
                super::native_frames::NativeFrame::Function(name),
                arguments,
            );
        }
        if self.call_stack.memory.is_exceeded() {
            return Err(self.memory_native_error(name, arguments));
        }
        if matches!(&error, NativeError::Unwind(unwind) if unwind.0.is::<PropertyViewRequest>()) {
            Ok(Some(BatchExit::NativeView(destination, Box::new(error))))
        } else {
            Err(error)
        }
    }
}

/// Whether the arguments in `slots` are what the parameters of `entry` take
/// as they are (see [`accepts_with_references`]), and none is an object
/// that the function's object handler would take instead.
#[inline]
pub(crate) fn accepts_lean_window(
    registry: &phera_extension_api::Registry,
    entry: FunctionEntry,
    slots: &[Option<Value>],
) -> bool {
    accepts_with_references(entry.params, slots)
        && (!matches!(slots.first(), Some(Some(Value::Object(_))))
            || registry.object_handler(entry.name).is_none())
}

/// What [`accepts`](super::native_signature::accepts) takes, and also a
/// variable passed to a by-reference parameter, as in
/// `preg_match($pattern, $subject, $matches)`: the send has made `$matches` a reference already (an undefined
/// variable becomes a reference to null), and a parameter of any type takes
/// it as it is, since the binder would convert nothing inside it. So does
/// `array_pop(array &$array)` a variable that holds an array. Every other
/// argument must be of a type its parameter takes as it is.
///
/// A by-value variadic parameter (`array_merge(array ...$arrays)`,
/// `array_push(array &$array, mixed ...$values)`) takes each argument past
/// the others by the same rule, read as a plain parameter of its type, as
/// `CallNativeDirect` passes them (see `NativeLink`).
fn accepts_with_references(parameters: &[Param], slots: &[Option<Value>]) -> bool {
    let variadic = parameters
        .last()
        .filter(|last| last.variadic && !last.by_ref)
        .map(|last| {
            let mut parameter = *last;
            parameter.variadic = false;
            parameter
        });
    let fixed = match variadic {
        Some(_) => &parameters[..parameters.len() - 1],
        None => parameters,
    };
    (slots.len() <= fixed.len() || variadic.is_some())
        && fixed
            .get(slots.len()..)
            .is_none_or(|rest| rest.iter().all(|parameter| parameter.optional))
        && slots.iter().enumerate().all(|(index, slot)| {
            let Some(parameter) = fixed.get(index).or(variadic.as_ref()) else {
                return false;
            };
            match slot {
                Some(Value::Reference(cell)) => {
                    let mut held = *parameter;
                    held.by_ref = false;
                    parameter.by_ref
                        && !parameter.variadic
                        // The binder's own check: a variable being modified
                        // cannot be passed.
                        && cell.try_borrow_mut().is_ok_and(|value| {
                            matches!(parameter.ty, ParamType::Mixed | ParamType::Untyped)
                                || exact_types(&held).intersects(native_type(&value))
                        })
                }
                Some(value) => {
                    !parameter.by_ref && !parameter.variadic && takes_as_it_is(parameter, value)
                }
                None => false,
            }
        })
}

#[cfg(test)]
mod tests {
    use super::{NativeLink, PureNative};

    /// A call site copies its link out of its cell on every call: it must
    /// stay a few words (it was 72 bytes with the handler and the name).
    /// The lean body is resolved when the call is linked, a register-window
    /// body or a value-slice one: its tag takes the link from 24 bytes to 32,
    /// and saves the registry lookup of the window body at every call.
    #[test]
    fn native_links_stay_small() {
        assert!(std::mem::size_of::<Option<NativeLink>>() <= 32);
    }

    #[test]
    fn borrowed_string_windows_stop_at_the_first_incompatible_parameter() {
        use phera_extension_api::{FunctionEntry, Param, ParamType, Registry, Value};

        fn link(params: &'static [Param]) -> NativeLink {
            let mut registry = Registry::new();
            registry.string_window_function(
                FunctionEntry::lean("window_probe", params, |_, _| Ok(Value::Null)),
                |_, _| Ok(Value::Null),
                |_, _, _| Some(Value::Null),
            );
            NativeLink::new(*registry.get_function("window_probe").unwrap(), &registry).unwrap()
        }

        const TEXT: Param = Param::new("text", ParamType::String);
        const OFFSET: Param = Param::new("offset", ParamType::Int);
        const LENGTH: Param = Param::new("length", ParamType::Int);
        const ENCODING: Param = Param::new("encoding", ParamType::String);
        const PREFIX: &[Param] = &[TEXT, OFFSET.optional(), ENCODING.optional()];
        const REFERENCE: &[Param] = &[TEXT, OFFSET.by_ref(), LENGTH];
        let prefix = link(PREFIX);
        assert!(!prefix.accepts_string_window(0));
        assert!(prefix.accepts_string_window(1));
        assert!(prefix.accepts_string_window(2));
        assert!(!prefix.accepts_string_window(3));
        assert!(!link(REFERENCE).accepts_string_window(3));
        assert!(!link(&[OFFSET]).accepts_string_window(1));
        let full = link(&[TEXT, OFFSET, LENGTH, ENCODING]);
        assert!(full.accepts_string_window(3));
        assert!(!full.accepts_string_window(4));
        // Signature shape does not replace the required-argument check.
        assert!(!full.takes(3));
    }

    /// `from_index` inverts the discriminant, which `call_prepared_native`
    /// keeps in a byte.
    #[test]
    fn pure_natives_round_trip_through_their_index() {
        for (index, pure) in PureNative::ALL.iter().enumerate() {
            assert_eq!(*pure as usize, index);
            assert!(PureNative::from_index(index as u8) == Some(*pure));
        }
        assert!(PureNative::from_index(PureNative::ALL.len() as u8).is_none());
    }
}
