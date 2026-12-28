//! Built-in functions called from compiled code.
//!
//! ```php
//! if (str_starts_with($path, '/api')) { ... }   // frameless
//! $row = json_decode($text, true);              // quiet, or replayed
//! ```
//!
//! A frameless call reads its arguments and, for an exact string handler,
//! the current request settings. It cannot change PHP state or call user
//! code. When it would warn or throw, compiled code leaves and the
//! interpreter makes the call again, so that the diagnostic gets its trace.
//! Any other synchronous one runs once; what it raised is published from
//! the frame of the waiting body.

use phera_bytecode::TypeMask;
use phera_extension_api::{FunctionEntry, NativeFn, NativeId, Registry, StringWindowFn};
use phera_value::Shared;
use phera_value::{PhpArray, ShortStr, Value};
use std::cell::RefCell;
use std::sync::Arc;

use super::abi::{Aot2Exit, Aot2Res, Aot2Val};
use super::frames::call_at;
use super::heap::Heap;
use super::words::{WordNative, word_native};
use super::world::Query;
use crate::Vm;
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::fast_natives::eval_borrowed;
use crate::calls::native_loop_starts::LoopBuiltin;
use crate::calls::native_signature::{exact_types, native_type};
use crate::calls::sync_native::{NativeLink, PureNative};
use crate::typed_references::dissolve_property;

/// Functions whose answer depends on their arguments only, so that calling
/// one a second time, for its diagnostic, changes nothing. Parameters by
/// reference, request state, settings and callbacks all rule a function out.
/// The names are those of compiled calls: [`phera_source::TWO_ARGUMENTS`].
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
    ("assert", TypeMask::BOOL),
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
    ("max\0two", UNKNOWN),
    ("md5", TypeMask::STRING),
    ("min\0two", UNKNOWN),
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
    ("stripos", POSITION),
    ("strncasecmp", TypeMask::INT),
    ("strncmp", TypeMask::INT),
    ("strpos", POSITION),
    ("strrev", TypeMask::STRING),
    ("strrpos", POSITION),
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
const POSITION: TypeMask = TypeMask::INT.union(TypeMask::FALSE);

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

/// Functions of [`BY_REFERENCE`] that raise nothing for an array and
/// arguments of the declared types, so they can run on the array of a
/// property without anybody seeing the property meanwhile. A full array is
/// the exception, and is looked for before.
pub const CHANGES_ARRAYS: &[&str] = &[
    "array_pop",
    "array_push",
    "array_shift",
    "array_unshift",
    "end",
    "krsort",
    "ksort",
    "next",
    "prev",
    "reset",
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
    /// What the first arguments of a frameless call can be, so that it
    /// answers unless something about the values themselves is unusual.
    pub accepts: [TypeMask; FRAMELESS_ARGUMENTS],
}

/// The arguments of a call without a frame.
const FRAMELESS_ARGUMENTS: usize = 3;

/// See [`NativeFacts::accepts`].
fn accepted(entry: &FunctionEntry) -> [TypeMask; FRAMELESS_ARGUMENTS] {
    let numbers = matches!(entry.name, "max" | "min");
    let lean = matches!(entry.handler, NativeFn::Lean(_));
    std::array::from_fn(|index| {
        let last = entry.params.last().filter(|last| last.variadic);
        let Some(&(mut parameter)) = entry.params.get(index).or(last) else {
            return UNKNOWN;
        };
        parameter.variadic = false;
        let mask = exact_types(&parameter);
        if numbers {
            TypeMask::INT.union(TypeMask::FLOAT)
        } else if mask.0 & TypeMask::MIXED.0 == TypeMask::MIXED.0 {
            TypeMask(u16::MAX)
        } else if !lean && mask.intersects(TypeMask::STRING) {
            // `str_replace([..], [..], $text)` can convert elements.
            TypeMask(mask.0 & !TypeMask::ARRAY.0)
        } else {
            mask
        }
    })
}

/// The natives of a registry, the frameless ones first: their places are
/// the numbers generated code calls them by.
pub fn native_facts(registry: &Registry) -> Vec<NativeFacts> {
    let mut facts: Vec<NativeFacts> = FRAMELESS
        .iter()
        .filter_map(|&(name, returns)| {
            let entry = registry.get_called_function(name)?;
            (is_quiet(entry) || word_native(name).is_some()).then(|| NativeFacts {
                name: name.to_owned(),
                frameless: true,
                references: 0,
                returns,
                accepts: accepted(entry),
            })
        })
        .collect();
    // A registered string window can read request settings but must
    // decline before any observable effect. Only its exact handler may
    // run without a frame. Keep the existing pure function numbers stable.
    for entry in registry.functions() {
        if registry.string_window_body(entry.id).is_some()
            && entry.params.iter().all(|p| !p.by_ref)
            && !facts
                .iter()
                .any(|f| f.name.eq_ignore_ascii_case(entry.name))
        {
            facts.push(NativeFacts {
                name: entry.name.to_ascii_lowercase(),
                frameless: true,
                references: 0,
                returns: UNKNOWN,
                accepts: accepted(entry),
            });
        }
    }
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
            accepts: [UNKNOWN; FRAMELESS_ARGUMENTS],
        });
    }
    // Compiled code calls these by a name of their own.
    for entry in registry.two_argument_functions() {
        let name = format!("{}{}", entry.name, phera_source::TWO_ARGUMENTS);
        if known.contains(&name) {
            continue;
        }
        facts.push(NativeFacts {
            name,
            frameless: false,
            references: 0,
            returns: UNKNOWN,
            accepts: [UNKNOWN; FRAMELESS_ARGUMENTS],
        });
    }
    facts
}

fn is_quiet(entry: &FunctionEntry) -> bool {
    matches!(entry.handler, NativeFn::Lean(_)) && entry.params.iter().all(|param| !param.by_ref)
        || crate::calls::sync_native::PureNative::for_name(entry.name).is_some()
}

/// A short str_pad result fits entirely in a word. Read only exact
/// arguments, so that validation, coercions and errors stay with PHP.
fn short_pad(heap: &Heap, args: &[Aot2Val]) -> Option<Aot2Val> {
    let (&[text, width], rest) = args.split_first_chunk::<2>()?;
    if !text.is_string() || !width.is_int48() {
        return None;
    }
    let mut pad_bytes = [0; Aot2Val::SMALL_STR_MAX];
    let (pad, side) = match *rest {
        [] => (b" ".as_slice(), 1),
        [pad] if pad.is_string() => (heap.bytes(pad, &mut pad_bytes), 1),
        [pad, side] if pad.is_string() && side.is_int48() => {
            (heap.bytes(pad, &mut pad_bytes), side.small_int())
        }
        _ => return None,
    };
    let width = usize::try_from(width.small_int()).ok()?;
    let mut buf = [0; Aot2Val::SMALL_STR_MAX];
    let result = buf.get_mut(..width)?;
    let mut bytes = [0; Aot2Val::SMALL_STR_MAX];
    let input = heap.bytes(text, &mut bytes);
    if input.len() >= width {
        return Aot2Val::small_str(input);
    }
    if pad.is_empty() {
        return None;
    }
    let missing = width - input.len();
    let before = match side {
        0 => missing,     // STR_PAD_LEFT
        1 => 0,           // STR_PAD_RIGHT
        2 => missing / 2, // STR_PAD_BOTH
        _ => return None,
    };
    let (left, rest) = result.split_at_mut(before);
    let (middle, right) = rest.split_at_mut(input.len());
    middle.copy_from_slice(input);
    for part in [left, right] {
        for (byte, &fill) in part.iter_mut().zip(pad.iter().cycle()) {
            *byte = fill;
        }
    }
    Aot2Val::small_str(result)
}

/// A frameless native as the VM calls it.
#[derive(Clone, Copy)]
pub(super) enum Frameless {
    Pure(NativeLink),
    Pad(NativeLink),
    /// Answered from the words, or else as `Pure` does if it can.
    Word(WordNative, Option<NativeLink>),
    String {
        arities: u8,
        body: StringWindowFn,
    },
    Missing,
}

impl Vm {
    pub(super) fn link_frameless(&self, names: &[&str]) -> Arc<[Frameless]> {
        names
            .iter()
            .map(|name| {
                let Some(entry) = self.registry.get_called_function(name) else {
                    return Frameless::Missing;
                };
                let Some(link) = NativeLink::new(*entry, &self.registry) else {
                    return Frameless::Missing;
                };
                if let Some(word) = word_native(name) {
                    Frameless::Word(word, is_quiet(entry).then_some(link))
                } else if let Some(body) = self.registry.string_window_body(entry.id) {
                    let mut arities = 0;
                    for n in 1..=3 {
                        if link.takes(n) && link.accepts_string_window(n) {
                            arities |= 1 << n;
                        }
                    }
                    Frameless::String { arities, body }
                } else if FRAMELESS.iter().any(|&(pure, _)| pure == *name) && is_quiet(entry) {
                    if *name == "str_pad" {
                        Frameless::Pad(link)
                    } else {
                        Frameless::Pure(link)
                    }
                } else {
                    Frameless::Missing
                }
            })
            .collect()
    }

    /// The hot path: a table look-up, then a pure word operation or an
    /// exact string window, both without exporting an argument. The lean
    /// fallback that exports every argument is outlined and cold.
    #[inline(always)]
    pub(super) fn call_frameless<const N: usize>(
        &mut self,
        native: u32,
        args: [Aot2Val; N],
        take: u32,
    ) -> Aot2Res {
        let link = match self.aot2.natives.get(native as usize).copied() {
            Some(Frameless::Pure(link)) => link,
            Some(Frameless::Word(word, link)) => {
                if let Some(answer) = word(self.request_heap_mut(), &args) {
                    self.release_taken(&args, take);
                    return Aot2Res::new(answer);
                }
                match link {
                    Some(link) => link,
                    None => return Aot2Res::DECLINED,
                }
            }
            Some(Frameless::Pad(link)) => {
                if link.takes(N)
                    && let Some(answer) = short_pad(self.request_heap(), &args)
                {
                    self.release_taken(&args, take);
                    return Aot2Res::new(answer);
                }
                link
            }
            Some(Frameless::String { arities, body }) if arities & (1 << N) != 0 => {
                let Some(answer) = self.borrowed_string(body, &args) else {
                    return Aot2Res::DECLINED;
                };
                self.release_taken(&args, take);
                return Aot2Res::new(self.request_heap_mut().import(answer));
            }
            _ => return Aot2Res::DECLINED,
        };
        if !link.takes(N) || args.iter().any(|arg| arg.is_iterator()) {
            return Aot2Res::DECLINED;
        }
        if let Some(pure) = link.pure {
            // A word already carries every tag needed by these pure calls.
            // Consume transferred arguments only after the operation succeeds.
            if let Some(value) = word_result(pure, &args) {
                self.release_taken(&args, take);
                return Aot2Res::new(value);
            }
            // A counted word already has an addressable value. Borrow it for
            // validation and evaluation without changing its PHP refcount.
            let answer = with_borrowed_slots::<N, _>(self.request_heap(), &args, |slots| {
                link.accepts_borrowed(slots)
                    .then(|| eval_borrowed(pure, slots))
            });
            match answer {
                None => return Aot2Res::DECLINED,
                Some(None) => {}
                Some(Some(answer)) => {
                    self.release_taken(&args, take);
                    return Aot2Res::new(self.request_heap_mut().import(answer));
                }
            }
        }
        self.call_frameless_lean(link, &args, take)
    }

    /// The lean fallback: export every argument to a `Value` window and run
    /// the handler. Cold, so the hot path above stays small in the body.
    #[cold]
    #[inline(never)]
    fn call_frameless_lean<const N: usize>(
        &mut self,
        link: NativeLink,
        args: &[Aot2Val; N],
        take: u32,
    ) -> Aot2Res {
        let Some(body) = link.lean else {
            return Aot2Res::DECLINED;
        };
        self.classes.flush_recycled();
        let values: [Option<Value>; N] =
            std::array::from_fn(|i| Some(self.request_heap().export(args[i])));
        if link.pure.is_none() && !link.accepts(&values) {
            return Aot2Res::DECLINED;
        }
        let Ok(answer) = self.run_lean_quietly(body, &values, false) else {
            return Aot2Res::DECLINED;
        };
        drop(values);
        self.release_taken(args, take);
        Aot2Res::new(self.request_heap_mut().import(answer))
    }

    pub(super) fn release_taken(&mut self, args: &[Aot2Val], take: u32) {
        for (index, &arg) in args.iter().enumerate() {
            if take >> index & 1 != 0 && arg.is_rc() {
                self.request_heap_mut().dec(arg);
            }
        }
    }

    /// Four arguments exceed the generated frameless ABI. The quiet hook
    /// already has the resolved native and the original word window.
    pub(super) fn quiet_pad(&self, link: NativeLink, args: &[Aot2Val]) -> Option<Aot2Val> {
        let entry = self.registry.function_at(link.id)?;
        if entry.name != "str_pad" || !is_quiet(entry) {
            return None;
        }
        short_pad(self.request_heap(), args)
    }

    pub(super) fn quiet_link(&mut self, id: NativeId) -> Option<NativeLink> {
        let link = self.native_link(id)?;
        (!link.selects()).then_some(link)
    }

    // Use the same exact, non-diagnostic signature as the interpreter. No
    // ownership changes until the extension accepts the argument window.
    pub(super) fn borrowed_native(&self, link: NativeLink, args: &[Aot2Val]) -> Option<Value> {
        if !link.accepts_string_window(args.len()) {
            return None;
        }
        let body = self.registry.string_window_body(link.id)?;
        self.borrowed_string(body, args)
    }

    fn borrowed_string(&self, body: StringWindowFn, args: &[Aot2Val]) -> Option<Value> {
        let (&first, rest) = args.split_first()?;
        let mut short = ShortStr::default();
        let text = self.request_heap().str_ref(first, &mut short)?;
        match rest {
            [] => body(&self.state, text, &[]),
            [a] if a.is_int48() => body(&self.state, text, &[a.small_int()]),
            [a, b] if a.is_int48() && b.is_int48() => {
                body(&self.state, text, &[a.small_int(), b.small_int()])
            }
            _ => None,
        }
    }

    /// A query that needs no more than the request's tables: no class to
    /// load, nothing to convert, no look at the caller.
    pub(super) fn answer_query(&self, query: Query, args: &[Aot2Val]) -> Option<Value> {
        if args.len() > 3 || args.iter().any(|arg| arg.is_undef() || arg.is_iterator()) {
            return None;
        }
        let heap = self.request_heap();
        match query {
            Query::Class(function) => {
                let mut window = [const { None }; 3];
                for (slot, &arg) in window.iter_mut().zip(args) {
                    *slot = Some(heap.export(arg));
                }
                self.classes
                    .plain_class_answer(function, &window[..args.len()])
            }
            Query::FunctionExists => {
                let &[name] = args else { return None };
                let mut temp = Value::Null;
                let name = heap.view(name, &mut temp).as_str_bytes()?;
                let name = str::from_utf8(name).ok()?;
                let name = name.strip_prefix('\\').unwrap_or(name);
                Some(Value::Bool(self.exists(name)))
            }
            // Its callback has to run, or be looked at, first.
            Query::ArrayMap | Query::Other => None,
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
            // A pure answer needs no owned argument window. On a type miss
            // the prepared call must still produce PHP's normal diagnostic.
            let accepted = if let Some(pure) = link.pure {
                if let Some(answer) = word_result(pure, args) {
                    self.release_taken(args, take);
                    return Aot2Exit::Return(answer);
                }
                let (accepted, answer) =
                    with_borrowed_slots::<4, _>(self.request_heap(), args, |slots| {
                        let accepted = link.accepts_borrowed(slots);
                        (
                            accepted,
                            if accepted {
                                eval_borrowed(pure, slots)
                            } else {
                                None
                            },
                        )
                    });
                if let Some(answer) = answer {
                    self.release_taken(args, take);
                    return Aot2Exit::Return(self.request_heap_mut().import(answer));
                }
                accepted
            } else {
                true
            };
            let mut window = [const { None }; 4];
            if accepted {
                for (slot, &arg) in window.iter_mut().zip(args) {
                    *slot = Some(self.request_heap().export(arg));
                }
            }
            let values = &window[..args.len()];
            if accepted && (link.pure.is_some() || link.accepts(values)) {
                let Some(call) = call_at(&self.code, caller, frame.resume_pc as usize) else {
                    return Aot2Exit::DECLINED;
                };
                if let Some(body) = link.lean {
                    let strict = self.code.facts(caller).strict_types();
                    self.classes.flush_recycled();
                    let raised = match self.run_lean_quietly(body, values, strict) {
                        Ok(answer) => {
                            self.release_taken(args, take);
                            return Aot2Exit::Return(self.request_heap_mut().import(answer));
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
                    // The exported window already holds every argument: hand
                    // it over and give up the taken words, instead of taking
                    // or exporting each argument again.
                    let arguments = window.map(Option::unwrap_or_default);
                    self.release_taken(args, take);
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
        if let Some(builtin) = LoopBuiltin::at(&self.registry, id)
            && let Some(exit) = self.answer_loop(builtin, args, take)
        {
            return exit;
        }
        self.call_prepared(args, take, move |vm| {
            let callee = vm.code.native_callee(entry);
            vm.prepare_call(callee)
        })
    }

    /// A built-in over an array whose callback is a closure, from the words
    /// of its arguments: its answer when the callback needs no frame
    /// ([`Vm::answer_leaf_loop`]), otherwise the callbacks run without a
    /// prepared call of the built-in. `None`, with nothing changed, for
    /// other callbacks.
    pub(super) fn answer_loop(
        &mut self,
        builtin: LoopBuiltin,
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let mut window = [const { None }; 3];
        if args.len() > window.len() || !args.iter().any(|arg| arg.is_object()) {
            return None;
        }
        for (slot, &arg) in window.iter_mut().zip(args) {
            *slot = Some(self.request_heap().export(arg));
        }
        let window = &mut window[..args.len()];
        if let Some(result) = self.answer_leaf_loop(builtin, window) {
            window.fill(None);
            self.release_taken(args, take);
            return Some(Aot2Exit::Return(self.request_heap_mut().import(result)));
        }
        let call = self.compiled_loop(builtin, window)?;
        let destination = self.result_register()?;
        self.flush_shadows();
        if self.call_stack.nests_too_deep(&self.code) {
            return None;
        }
        self.release_taken(args, take);
        let place = (self.call_stack.depth(), self.registers.len());
        let started = self.start_compiled_loop(call, window, destination);
        Some(self.after_native(place, started.map(|()| None), destination))
    }

    /// What a variable of the waiting body holds.
    fn within_variable<T>(&self, word: Aot2Val, test: impl FnOnce(&Value) -> T) -> Option<T> {
        if word.is_ref() {
            return self.request_heap().within(word, test);
        }
        let mut temp = Value::Null;
        Some(test(self.request_heap().view(word, &mut temp)))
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
        let exit = self.native_by_link(id, args, take, refs);
        if exit != Aot2Exit::DECLINED {
            return exit;
        }
        match self.registry.function_at(id).copied() {
            Some(entry) => self.native_by_frame(entry, args, take, refs),
            None => exit,
        }
    }

    /// The call without a prepared one, for the functions of
    /// [`BY_REFERENCE`] on arguments of the declared types.
    fn native_by_link(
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
        let Some(entry) = self.registry.function_at(id) else {
            return Aot2Exit::DECLINED;
        };
        // A link has the first few parameters: `preg_match()` takes five.
        let is_longer = count > LINKED && count <= entry.params.len() && !link.selects();
        if count > REFERRED || !link.takes(count) && !is_longer || link.selects() {
            return Aot2Exit::DECLINED;
        }
        let accepts = |index: usize, value: &Option<Value>| match entry.params.get(index) {
            Some(parameter) if index >= LINKED => value
                .as_ref()
                .is_some_and(|value| exact_types(parameter).intersects(native_type(value))),
            _ => link.accepts_at(index, value),
        };
        let Some(call) = call_at(&self.code, caller, frame.resume_pc as usize) else {
            return Aot2Exit::DECLINED;
        };
        let is_variable = |index: usize| refs >> index & 1 != 0;
        // Export the by-value arguments; a by-reference argument is validated
        // on a borrow of its word and only materialized into a fresh cell when
        // the call commits, so its value is moved, not copied and discarded.
        let mut values = [const { None }; REFERRED];
        for (index, (value, &arg)) in values.iter_mut().zip(args.iter()).enumerate() {
            if !is_variable(index) {
                *value = Some(self.request_heap().export(arg));
            }
        }
        // `array_pop(array &$array)`: what the variable holds has to have the
        // type, as the reference made for it is new.
        let mut parameters = entry.params.iter().enumerate().take(count);
        let fits = parameters.all(|(index, parameter)| {
            if !is_variable(index) {
                return true;
            }
            let mut parameter = *parameter;
            parameter.by_ref = false;
            let expected = exact_types(&parameter);
            let fits = |value: &Value| expected.intersects(native_type(value));
            self.within_variable(args[index], fits) == Some(true)
        });
        let given = values
            .iter()
            .take(count)
            .enumerate()
            .filter(|&(index, _)| !is_variable(index));
        if !fits
            || !given
                .into_iter()
                .all(|(index, value)| accepts(index, value))
        {
            return Aot2Exit::DECLINED;
        }
        let Some((handler, name)) = link.select_body(&self.registry, &values[..count]) else {
            return Aot2Exit::DECLINED;
        };
        let known = BY_REFERENCE.binary_search_by_key(&name, |&(known, _)| known);
        let Ok(known) = known else {
            return Aot2Exit::DECLINED;
        };
        // The elements of a by-reference array are compared, which can call
        // `__toString()`; only an always-by-reference native may see objects.
        if !BY_REFERENCE[known].1 {
            let holds_object = |value: &Value| match value {
                Value::Array(array) => array.iter().any(|(_, value)| {
                    matches!(
                        value,
                        Value::Object(_) | Value::Array(_) | Value::Reference(_)
                    )
                }),
                _ => false,
            };
            let has_objects = (0..count).any(|index| {
                is_variable(index) && self.within_variable(args[index], holds_object) != Some(false)
            });
            if has_objects {
                return Aot2Exit::DECLINED;
            }
        }
        // A lean handler cannot inspect the stack. Keep the compiled callers
        // in shadow frames until a diagnostic actually needs a PHP trace.
        if link.lean.is_none() {
            self.flush_shadows();
        } else {
            self.settle_objects();
        }
        // Commit: a by-reference argument moves its value into a fresh cell;
        // a moved by-value argument gives up its word.
        for (index, value) in values[..count].iter_mut().enumerate() {
            let arg = args[index];
            if is_variable(index) && arg.is_ref() {
                *value = Some(self.request_heap().export(arg));
                if take >> index & 1 != 0 {
                    self.request_heap_mut().dec(arg);
                }
            } else if is_variable(index) {
                let taken = self.request_heap_mut().take(arg);
                *value = Some(Value::Reference(Shared::new(RefCell::new(taken))));
            } else if take >> index & 1 != 0 && arg.is_rc() {
                self.request_heap_mut().dec(arg);
            }
        }
        let (place, result) = if let Some(body) = link.lean {
            let strict = self.code.facts(caller).strict_types();
            match self.run_lean_quietly(body, &values[..count], strict) {
                Ok(answer) => {
                    self.write_back_refs((args, refs), values);
                    return self.finish_callee(answer);
                }
                Err(raised) => {
                    self.flush_shadows();
                    let place = (self.call_stack.depth(), self.registers.len());
                    let replay = raised.replay(name, &values[..count], call.dst);
                    (place, self.replay_lean(replay))
                }
            }
        } else {
            let place = (self.call_stack.depth(), self.registers.len());
            let arguments = values.map(Option::unwrap_or_default);
            let result = self.invoke_sync_function(
                name,
                handler,
                &arguments[..count],
                call.dst,
                ArgumentBinding::Caller,
            );
            values = arguments.map(Some);
            (place, result)
        };
        self.write_back_refs((args, refs), values);
        self.after_native(place, result, call.dst)
    }

    /// [`CHANGES_ARRAYS`] on the array in slot `slot` of an object.
    pub(super) fn native_on_slot(
        &mut self,
        id: NativeId,
        (this, slot): (u32, u32),
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Val> {
        let link = self.native_link(id)?;
        let body = link.lean?;
        let count = args.len() + 1;
        if count > REFERRED || link.selects() || !link.takes(count) {
            return None;
        }
        self.request_heap_mut().settle();
        let mut values = [const { None }; REFERRED];
        for (index, &arg) in args.iter().enumerate() {
            let value = Some(self.request_heap().export(arg));
            if arg.is_ref() || index + 1 < LINKED && !link.accepts_at(index + 1, &value) {
                return None;
            }
            values[index + 1] = value;
        }
        // The object keeps the slot; for the call it is empty.
        let object = self.aot2_object(this)?;
        let array = object.update(|properties| {
            properties.layout()?;
            let target = properties.slot_mut(slot as usize)?;
            if target.is_reference() && !dissolve_property(object, target) {
                return None;
            }
            let has_room = |array: &PhpArray| {
                let next = array.next_free_index();
                next.is_some_and(|next| next.checked_add(count as i64).is_some())
            };
            match target {
                Value::Array(array) if has_room(array) => {
                    Some(std::mem::replace(target, Value::Null))
                }
                _ => None,
            }
        });
        let cell = Shared::new(RefCell::new(array.flatten()?));
        values[0] = Some(Value::Reference(Shared::clone(&cell)));
        let answer = self.run_lean_quietly(body, &values[..count], true);
        values[0] = None;
        let array = match Shared::try_unwrap(cell) {
            Ok(cell) => cell.into_inner(),
            Err(cell) => cell.borrow().clone(),
        };
        self.aot2_object(this)?.update(|properties| {
            if let Some(target) = properties.slot_mut(slot as usize) {
                *target = array;
            }
        });
        debug_assert!(answer.is_ok(), "a function that raises nothing");
        let answer = answer.ok()?;
        self.release_taken(args, take);
        Some(self.request_heap_mut().import(answer))
    }

    fn write_back_refs(
        &mut self,
        (args, refs): (&mut [Aot2Val], u32),
        values: [Option<Value>; REFERRED],
    ) {
        for (index, (arg, argument)) in args.iter_mut().zip(values).enumerate() {
            // One that is a reference in the body as well has the value.
            if refs >> index & 1 != 0
                && !arg.is_ref()
                && let Some(Value::Reference(cell)) = argument
            {
                let value = match Shared::try_unwrap(cell) {
                    Ok(cell) => cell.into_inner(),
                    Err(cell) => cell.borrow().clone(),
                };
                *arg = self.request_heap_mut().import(value);
            }
        }
    }

    /// The link of a native function, made once per request.
    fn native_link(&mut self, id: NativeId) -> Option<NativeLink> {
        let place = id.0 as usize;
        if let Some(&known @ 1..) = self.aot2.link_places.get(place) {
            return self.aot2.links[usize::from(known) - 1];
        }
        let entry = *self.registry.function_at(id)?;
        let link = NativeLink::new(entry, &self.registry);
        if self.aot2.link_places.len() <= place {
            self.aot2.link_places.resize(place + 1, 0);
        }
        if let Ok(known) = u16::try_from(self.aot2.links.len() + 1) {
            self.aot2.links.push(link);
            self.aot2.link_places[place] = known;
        }
        link
    }
}

/// The parameters a [`NativeLink`] describes.
const LINKED: usize = 4;

/// The arguments a call that writes to its variables has at most.
const REFERRED: usize = 6;

/// Runs `f` on the borrowed slots of a native call's arguments: a counted
/// word's heap cell, or a scalar temporary. Validating and answering a
/// pure native on them exports no counted argument.
#[inline]
fn with_borrowed_slots<const N: usize, R>(
    heap: &Heap,
    args: &[Aot2Val],
    f: impl FnOnce(&[&Option<Value>]) -> R,
) -> R {
    debug_assert!(args.len() <= N);
    let mut temps = [const { None }; N];
    let mut slots: [&Option<Value>; N] = [&None; N];
    for ((slot, temp), &arg) in slots.iter_mut().zip(&mut temps).zip(args) {
        *slot = heap.view_slot(arg, temp);
    }
    f(&slots[..args.len()])
}

/// Returns an immediate word without converting any counted argument.
#[inline]
fn word_result(pure: PureNative, args: &[Aot2Val]) -> Option<Aot2Val> {
    let &[v] = args else { return None };
    if v.is_undef() || v.is_ref() || v.is_iterator() {
        return None;
    }
    Some(match pure {
        PureNative::IsNull => Aot2Val::bool(v.is_null()),
        PureNative::IsBool => Aot2Val::bool(v.is_bool()),
        PureNative::IsInt => Aot2Val::bool(v.is_int()),
        PureNative::IsFloat => Aot2Val::bool(v.is_float()),
        PureNative::IsString => Aot2Val::bool(v.is_string()),
        PureNative::IsArray => Aot2Val::bool(v.is_array()),
        PureNative::Abs if v.is_int48() => Aot2Val::int48(v.small_int().abs())?,
        PureNative::Abs if v.is_float() => Aot2Val::float(v.as_float().abs()),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_calls_decline_before_consuming_non_immediate_arguments() {
        use PureNative::*;
        for word in [
            Aot2Val::UNDEF,
            Aot2Val::other(Aot2Val::TAG_REF, 0),
            Aot2Val::other(Aot2Val::OTHER_ITER, 0),
        ] {
            assert_eq!(word_result(IsInt, &[word]), None);
        }
        let wide = Aot2Val::other(Aot2Val::TAG_WIDE_INT, 0);
        assert_eq!(word_result(IsInt, &[wide]), Some(Aot2Val::TRUE));
        assert_eq!(word_result(Abs, &[wide]), None);
        let min = Aot2Val::int48(-(1 << 47)).unwrap();
        assert_eq!(word_result(Abs, &[min]), None);
        assert_eq!(
            word_result(Abs, &[Aot2Val::float(-0.0)]),
            Some(Aot2Val::float(0.0))
        );
        assert_eq!(
            word_result(IsString, &[Aot2Val::EMPTY_STR]),
            Some(Aot2Val::TRUE)
        );
        assert_eq!(word_result(IsBool, &[]), None);
    }

    #[test]
    fn borrowed_slots_read_counted_words_from_their_cells() {
        use phera_value::PhpString;
        let mut heap = Heap::default();
        let wide = heap.import(Value::Int(i64::MAX));
        assert!(wide.is_rc());
        let text = heap.import(Value::String(PhpString::from(&b"longer than five"[..])));
        assert!(text.is_rc());
        let small = Aot2Val::int48(7).unwrap();
        assert!(!small.is_rc());
        let args = [wide, text, small];
        with_borrowed_slots::<4, _>(&heap, &args, |slots| {
            assert_eq!(slots.len(), 3);
            // A counted word is borrowed as its heap cell, not exported.
            assert!(std::ptr::eq(
                slots[0],
                &heap.cells[heap.live_index(wide.handle())]
            ));
            assert!(std::ptr::eq(
                slots[1],
                &heap.cells[heap.live_index(text.handle())]
            ));
            // A scalar argument is a temporary holding its plain value.
            assert_eq!(slots[2].as_ref(), Some(&Value::Int(7)));
        });
        with_borrowed_slots::<4, _>(&heap, &[], |slots| assert_eq!(slots.len(), 0));
    }

    #[test]
    fn borrowed_slots_answer_like_the_exported_window() {
        use crate::calls::fast_natives::eval_pure_native;
        use phera_value::PhpString;
        let mut heap = Heap::default();
        let wide = heap.import(Value::Int(i64::MAX));
        let borrowed = with_borrowed_slots::<4, _>(&heap, &[wide], |slots| {
            eval_borrowed(PureNative::IsInt, slots)
        });
        let exported = [Some(heap.export(wide))];
        assert_eq!(borrowed, eval_pure_native(PureNative::IsInt, &exported));
        assert_eq!(borrowed, Some(Value::Bool(true)));
        let haystack = heap.import(Value::String(PhpString::from(&b"the quick brown fox"[..])));
        let needle = Aot2Val::small_str(b"the").unwrap();
        let args = [haystack, needle];
        let borrowed = with_borrowed_slots::<4, _>(&heap, &args, |slots| {
            eval_borrowed(PureNative::StrStartsWith, slots)
        });
        let exported: Vec<Option<Value>> = args.iter().map(|&arg| Some(heap.export(arg))).collect();
        assert_eq!(
            borrowed,
            eval_pure_native(PureNative::StrStartsWith, &exported)
        );
        assert_eq!(borrowed, Some(Value::Bool(true)));
    }
}
