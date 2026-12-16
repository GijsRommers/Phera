//! Built-in functions called from compiled code.
//!
//! ```php
//! if (str_starts_with($path, '/api')) { ... }   // frameless
//! $row = json_decode($text, true);              // quiet, or replayed
//! ```
//!
//! A *frameless* one computes its answer from its arguments and nothing
//! else. When it would warn or throw, compiled code leaves and the
//! interpreter makes the call again, so that the diagnostic gets its trace.
//! Any other synchronous one runs once; what it raised is published from
//! the frame of the waiting body.

use phera_bytecode::TypeMask;
use phera_extension_api::{FunctionEntry, NativeFn, NativeId, Registry};
use phera_value::Value;
use std::cell::RefCell;
use std::rc::Rc;

use super::abi::{Aot2Exit, Aot2Res, Aot2Val};
use super::frames::call_at;
use crate::Vm;
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::fast_natives::eval_pure_native;
use crate::calls::sync_native::NativeLink;

/// Functions whose answer depends on their arguments only, so that calling
/// one a second time, for its diagnostic, changes nothing. Parameters by
/// reference, request state, settings and callbacks all rule a function out.
const FRAMELESS: &[(&str, TypeMask)] = &[
    ("abs", UNKNOWN),
    ("array_change_key_case", TypeMask::ARRAY),
    ("array_chunk", TypeMask::ARRAY),
    ("array_column", TypeMask::ARRAY),
    ("array_combine", TypeMask::ARRAY),
    ("array_count_values", TypeMask::ARRAY),
    ("array_diff", TypeMask::ARRAY),
    ("array_diff_key", TypeMask::ARRAY),
    ("array_fill", TypeMask::ARRAY),
    ("array_fill_keys", TypeMask::ARRAY),
    ("array_first", UNKNOWN),
    ("array_flip", TypeMask::ARRAY),
    ("array_intersect", TypeMask::ARRAY),
    ("array_intersect_key", TypeMask::ARRAY),
    ("array_is_list", TypeMask::BOOL),
    ("array_key_exists", TypeMask::BOOL),
    ("array_key_first", UNKNOWN),
    ("array_key_last", UNKNOWN),
    ("array_keys", TypeMask::ARRAY),
    ("array_last", UNKNOWN),
    ("array_merge", TypeMask::ARRAY),
    ("array_pad", TypeMask::ARRAY),
    ("array_product", UNKNOWN),
    ("array_replace", TypeMask::ARRAY),
    ("array_reverse", TypeMask::ARRAY),
    ("array_search", UNKNOWN),
    ("array_slice", TypeMask::ARRAY),
    ("array_sum", UNKNOWN),
    ("array_unique", TypeMask::ARRAY),
    ("array_values", TypeMask::ARRAY),
    ("base64_decode", UNKNOWN),
    ("base64_encode", TypeMask::STRING),
    ("bin2hex", TypeMask::STRING),
    ("ceil", TypeMask::FLOAT),
    ("chr", TypeMask::STRING),
    ("chunk_split", TypeMask::STRING),
    ("cos", TypeMask::FLOAT),
    ("crc32", TypeMask::INT),
    ("ctype_alnum", TypeMask::BOOL),
    ("ctype_alpha", TypeMask::BOOL),
    ("ctype_digit", TypeMask::BOOL),
    ("ctype_lower", TypeMask::BOOL),
    ("ctype_punct", TypeMask::BOOL),
    ("ctype_space", TypeMask::BOOL),
    ("ctype_upper", TypeMask::BOOL),
    ("ctype_xdigit", TypeMask::BOOL),
    ("dechex", TypeMask::STRING),
    ("decbin", TypeMask::STRING),
    ("decoct", TypeMask::STRING),
    ("exp", TypeMask::FLOAT),
    ("explode", TypeMask::ARRAY),
    ("floor", TypeMask::FLOAT),
    ("fmod", TypeMask::FLOAT),
    ("hash", TypeMask::STRING),
    ("hash_equals", TypeMask::BOOL),
    ("hash_hmac", TypeMask::STRING),
    ("hexdec", UNKNOWN),
    ("htmlspecialchars", TypeMask::STRING),
    ("implode", TypeMask::STRING),
    ("in_array", TypeMask::BOOL),
    ("intdiv", TypeMask::INT),
    ("is_array", TypeMask::BOOL),
    ("is_bool", TypeMask::BOOL),
    ("is_float", TypeMask::BOOL),
    ("is_int", TypeMask::BOOL),
    ("is_null", TypeMask::BOOL),
    ("is_numeric", TypeMask::BOOL),
    ("is_string", TypeMask::BOOL),
    ("join", TypeMask::STRING),
    ("key_exists", TypeMask::BOOL),
    ("lcfirst", TypeMask::STRING),
    ("log", TypeMask::FLOAT),
    ("ltrim", TypeMask::STRING),
    ("max", UNKNOWN),
    ("md5", TypeMask::STRING),
    ("min", UNKNOWN),
    ("number_format", TypeMask::STRING),
    ("ord", TypeMask::INT),
    ("pi", TypeMask::FLOAT),
    ("pow", UNKNOWN),
    ("range", TypeMask::ARRAY),
    ("rawurldecode", TypeMask::STRING),
    ("rawurlencode", TypeMask::STRING),
    ("round", TypeMask::FLOAT),
    ("rtrim", TypeMask::STRING),
    ("sha1", TypeMask::STRING),
    ("sin", TypeMask::FLOAT),
    ("sprintf", TypeMask::STRING),
    ("sqrt", TypeMask::FLOAT),
    ("str_contains", TypeMask::BOOL),
    ("str_ends_with", TypeMask::BOOL),
    ("str_pad", TypeMask::STRING),
    ("str_repeat", TypeMask::STRING),
    ("str_replace", UNKNOWN),
    ("str_split", TypeMask::ARRAY),
    ("str_starts_with", TypeMask::BOOL),
    ("strcasecmp", TypeMask::INT),
    ("strcmp", TypeMask::INT),
    ("stripos", UNKNOWN),
    ("strncasecmp", TypeMask::INT),
    ("strncmp", TypeMask::INT),
    ("strpos", UNKNOWN),
    ("strrev", TypeMask::STRING),
    ("strrpos", UNKNOWN),
    ("strstr", UNKNOWN),
    ("strtolower", TypeMask::STRING),
    ("strtoupper", TypeMask::STRING),
    ("strtr", UNKNOWN),
    ("substr", TypeMask::STRING),
    ("substr_count", TypeMask::INT),
    ("substr_replace", UNKNOWN),
    ("tan", TypeMask::FLOAT),
    ("trim", TypeMask::STRING),
    ("ucfirst", TypeMask::STRING),
    ("ucwords", TypeMask::STRING),
    ("urldecode", TypeMask::STRING),
    ("urlencode", TypeMask::STRING),
];
/// What it answers is not recorded here.
const UNKNOWN: TypeMask = TypeMask(0);

/// Functions that replace a variable of their caller and run no PHP code,
/// with whether they do so for every argument. The others compare elements,
/// which can call `__toString()`.
const BY_REFERENCE: &[(&str, bool)] = &[
    ("array_pop", true),
    ("array_push", true),
    ("array_shift", true),
    ("array_splice", true),
    ("array_unshift", true),
    ("arsort", false),
    ("asort", false),
    ("end", true),
    ("krsort", true),
    ("ksort", true),
    ("next", true),
    ("preg_match", true),
    ("preg_match_all", true),
    ("prev", true),
    ("reset", true),
    ("rsort", false),
    ("sort", false),
];

/// What a build has to know about a native function.
pub struct NativeFacts {
    /// Lowercase.
    pub name: String,
    pub frameless: bool,
    /// Bit `i`: parameter `i` is by reference; the last bit for all others.
    pub references: u32,
    /// What it answers; empty when that is not known.
    pub returns: TypeMask,
}

/// The natives of a registry, the frameless ones first: their places are
/// the numbers generated code calls them by.
pub fn native_facts(registry: &Registry) -> Vec<NativeFacts> {
    let mut facts: Vec<NativeFacts> = FRAMELESS
        .iter()
        .filter(|(name, _)| registry.get_folded_function(name).is_some_and(is_quiet))
        .map(|&(name, returns)| NativeFacts {
            name: name.to_owned(),
            frameless: true,
            references: 0,
            returns,
        })
        .collect();
    let known: Vec<String> = facts.iter().map(|native| native.name.clone()).collect();
    for entry in registry.functions() {
        let name = entry.name.to_ascii_lowercase();
        if known.contains(&name) {
            continue;
        }
        let mut references = 0;
        for bit in 0..u32::BITS {
            let parameter = entry
                .params
                .get(bit as usize)
                .or_else(|| entry.params.last().filter(|last| last.variadic));
            references |= u32::from(parameter.is_some_and(|it| it.by_ref)) << bit;
        }
        facts.push(NativeFacts {
            name,
            frameless: false,
            references,
            returns: UNKNOWN,
        });
    }
    facts
}

fn is_quiet(entry: &FunctionEntry) -> bool {
    matches!(entry.handler, NativeFn::Lean(_)) && entry.params.iter().all(|param| !param.by_ref)
        || crate::calls::sync_native::PureNative::for_name(entry.name).is_some()
}

/// A frameless native as the VM calls it.
#[derive(Clone, Copy)]
pub(super) struct Frameless(Option<NativeLink>);

impl Vm {
    pub(super) fn link_frameless(&self, names: &[&str]) -> Vec<Frameless> {
        names
            .iter()
            .map(|name| {
                let entry = self.registry.get_folded_function(name);
                Frameless(entry.and_then(|entry| NativeLink::new(*entry, &self.registry)))
            })
            .collect()
    }

    #[inline]
    pub(super) fn call_frameless<const N: usize>(
        &mut self,
        native: u32,
        args: [Aot2Val; N],
        take: u32,
    ) -> Aot2Res {
        let Some(&Frameless(Some(link))) = self.aot2.natives.get(native as usize) else {
            return Aot2Res::DECLINED;
        };
        let values = args.map(|arg| Some(self.aot2.heap.export(arg)));
        if !link.takes(N) || !link.accepts(&values) {
            return Aot2Res::DECLINED;
        }
        let answer = match link.pure.and_then(|pure| eval_pure_native(pure, &values)) {
            Some(answer) => answer,
            None => {
                let Some(body) = link.lean else {
                    return Aot2Res::DECLINED;
                };
                match self.run_lean_quietly(body, &values, false) {
                    Ok(answer) => answer,
                    Err(_) => return Aot2Res::DECLINED,
                }
            }
        };
        drop(values);
        self.release_taken(&args, take);
        Aot2Res::new(self.aot2.heap.import(answer))
    }

    pub(super) fn release_taken(&mut self, args: &[Aot2Val], take: u32) {
        for (index, &arg) in args.iter().enumerate() {
            if take >> index & 1 != 0 && arg.is_rc() {
                self.aot2.heap.dec(arg);
            }
        }
    }

    /// A native function by its number, from a waiting frame.
    pub(super) fn slow_native(&mut self, id: NativeId, args: &[Aot2Val], take: u32) -> Aot2Exit {
        let Some(entry) = self.registry.function_at(id).copied() else {
            return Aot2Exit::DECLINED;
        };
        let by_reference = |index: usize| {
            let parameter = entry.params.get(index).or(entry.params.last());
            parameter.is_some_and(|parameter| parameter.by_ref)
        };
        if (0..args.len()).any(by_reference) {
            return Aot2Exit::DECLINED;
        }
        let Some((caller, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        if args.len() <= 4
            && let Some(link) = self.native_link(id)
            && link.takes(args.len())
        {
            let mut values = [const { None }; 4];
            for (value, &arg) in values.iter_mut().zip(args) {
                *value = Some(self.aot2.heap.export(arg));
            }
            let values = &values[..args.len()];
            if link.accepts(values) {
                if let Some(answer) = link.pure.and_then(|pure| eval_pure_native(pure, values)) {
                    self.release_taken(args, take);
                    return Aot2Exit::Return(self.aot2.heap.import(answer));
                }
                let Some(call) = call_at(&self.code, caller, frame.resume_pc as usize) else {
                    return Aot2Exit::DECLINED;
                };
                if let Some(body) = link.lean {
                    let strict = self.code.facts(caller).strict_types();
                    let raised = match self.run_lean_quietly(body, values, strict) {
                        Ok(answer) => {
                            self.release_taken(args, take);
                            return Aot2Exit::Return(self.aot2.heap.import(answer));
                        }
                        Err(raised) => raised,
                    };
                    self.release_taken(args, take);
                    self.flush_shadows();
                    let place = (self.call_stack.depth(), self.registers.len());
                    let replay = raised.replay(entry.name, values, call.dst);
                    let result = self.replay_lean(replay);
                    return self.after_native(place, result, call.dst);
                }
                if let Some((handler, name)) = link.select_body(&self.registry, values) {
                    self.flush_shadows();
                    let place = (self.call_stack.depth(), self.registers.len());
                    let mut arguments = [const { Value::Null }; 4];
                    for (argument, (index, &arg)) in
                        arguments.iter_mut().zip(args.iter().enumerate())
                    {
                        *argument = self.take_argument(arg, take >> index & 1 != 0);
                    }
                    let result = self.invoke_sync_function(
                        name,
                        handler,
                        &arguments[..args.len()],
                        call.dst,
                        ArgumentBinding::Caller,
                    );
                    return self.after_native(place, result, call.dst);
                }
            }
        }
        self.call_prepared(args, take, move |vm| {
            let callee = vm.code.native_callee(entry);
            vm.prepare_call(callee)
        })
    }

    /// `preg_match($pattern, $text, $matches)`: the bits of `refs` mark the
    /// arguments that are variables of the waiting body.
    pub(super) fn native_with_references(
        &mut self,
        id: NativeId,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit {
        let count = args.len();
        let place = (self.calling(), self.native_link(id));
        let (Some((caller, frame)), Some(link)) = place else {
            return Aot2Exit::DECLINED;
        };
        if count > 4 || !link.takes(count) || link.selects() {
            return Aot2Exit::DECLINED;
        }
        let is_variable = |index: usize| refs >> index & 1 != 0;
        let mut values = [const { None }; 4];
        for (index, (value, &arg)) in values.iter_mut().zip(args.iter()).enumerate() {
            let exported = self.aot2.heap.export(arg);
            *value = Some(match is_variable(index) {
                true => Value::Reference(Rc::new(RefCell::new(exported))),
                false => exported,
            });
        }
        let Some(call) = call_at(&self.code, caller, frame.resume_pc as usize) else {
            return Aot2Exit::DECLINED;
        };
        if !link.accepts(&values[..count]) {
            return Aot2Exit::DECLINED;
        }
        let Some((handler, name)) = link.select_body(&self.registry, &values[..count]) else {
            return Aot2Exit::DECLINED;
        };
        let known = BY_REFERENCE.binary_search_by_key(&name, |&(known, _)| known);
        let Ok(known) = known else {
            return Aot2Exit::DECLINED;
        };
        let has_objects = |value: &Option<Value>| match value {
            Some(Value::Reference(cell)) => match &*cell.borrow() {
                Value::Array(array) => array.iter().any(|(_, value)| {
                    matches!(
                        value,
                        Value::Object(_) | Value::Array(_) | Value::Reference(_)
                    )
                }),
                _ => false,
            },
            _ => false,
        };
        if !BY_REFERENCE[known].1 && values.iter().any(has_objects) {
            return Aot2Exit::DECLINED;
        }
        self.flush_shadows();
        let place = (self.call_stack.depth(), self.registers.len());
        let mut arguments = [const { Value::Null }; 4];
        for (index, (argument, value)) in arguments.iter_mut().zip(values).take(count).enumerate() {
            let arg = args[index];
            *argument = value.unwrap_or_default();
            if let Value::Reference(cell) = &*argument {
                // Moved, so that the only owner changes it in place.
                cell.replace(Value::Null);
                cell.replace(self.aot2.heap.take(arg));
            } else if take >> index & 1 != 0 && arg.is_rc() {
                self.aot2.heap.dec(arg);
            }
        }
        let result = self.invoke_sync_function(
            name,
            handler,
            &arguments[..count],
            call.dst,
            ArgumentBinding::Caller,
        );
        for (arg, argument) in args.iter_mut().zip(arguments) {
            if let Value::Reference(cell) = argument {
                let value = match Rc::try_unwrap(cell) {
                    Ok(cell) => cell.into_inner(),
                    Err(cell) => cell.borrow().clone(),
                };
                *arg = self.aot2.heap.import(value);
            }
        }
        self.after_native(place, result, call.dst)
    }

    /// The link of a native function, made once per request.
    fn native_link(&mut self, id: NativeId) -> Option<NativeLink> {
        if let Some(&(_, link)) = self.aot2.links.iter().find(|(known, _)| *known == id) {
            return link;
        }
        let entry = *self.registry.function_at(id)?;
        let link = NativeLink::new(entry, &self.registry);
        self.aot2.links.push((id, link));
        link
    }
}
