//! The built-ins of the CLI for the word VM (`phera_vm::word_vm`).
//!
//! ```text
//! strlen($s)            a kernel: arguments and result are 8-byte words
//! ucwords($s)           the extension's own function, through converted values
//! $date->format('Y')    a kernel for a method
//! $date->modify('+1 d') the extension's own method
//! ```
//!
//! [`RuntimeHost`] answers names with the extensions' registry. 94 built-ins
//! also have a kernel, kept in one flat table ([`KERNELS`]) in the order of
//! the extensions' `FramelessId`s. A kernel takes argument words of exactly
//! the types PHP declares; for anything else it declines and the call goes
//! through the extension's ordinary function, which converts, warns and
//! throws.

mod arrays;
mod context;
mod dates;
mod names;
mod reflection;
mod strings;

use std::collections::HashMap;
use std::sync::Arc;

use phera_bytecode::CompiledUnit;
use phera_extension_api::{
    ClassEntry, ClassKind, ConstantValue, MethodEntry, NativeError, Param, Registry, RequestState,
};
use phera_vm::word_vm::{
    FramelessFn, HostCall, HostClass, HostFunction, HostMethodEntry, HostSignature, Outcome,
    Program, Res, Unsupported, WordExit, WordHost, WordVal, WordVm,
};

/// What the host keeps during one run.
struct HostState {
    request: RequestState,
    /// `mb_internal_encoding()` and its relatives were not used, so text is
    /// UTF-8 and a bad byte is replaced by `?`.
    default_text: bool,
}

/// A kernel as it is written here: `None` declines.
type Kernel = fn(&mut WordVm<'_>, WordVal, WordVal, WordVal) -> Option<WordVal>;

/// Turns kernels into the entries of the flat table.
macro_rules! kernels {
    ($($name:literal => $kernel:path,)*) => {
        [$(($name, |vm, a, b, c| match ($kernel as Kernel)(vm, a, b, c) {
            Some(value) => WordExit::value(value),
            None => WordExit::DECLINED,
        }),)*]
    };
}

/// Every kernel at its `FramelessId`. A name with `::` is a method, whose
/// receiver is the first argument.
pub const KERNELS: [(&str, FramelessFn); 94] = kernels! {
    // phera_ext_standard::frameless
    "strlen" => strings::strlen,
    "substr" => strings::substr,
    "strpos" => strings::strpos,
    "stripos" => strings::stripos,
    "strrpos" => strings::strrpos,
    "strripos" => strings::strripos,
    "str_contains" => strings::str_contains,
    "str_starts_with" => strings::str_starts_with,
    "str_ends_with" => strings::str_ends_with,
    "str_replace" => strings::str_replace,
    "strtolower" => strings::strtolower,
    "strtoupper" => strings::strtoupper,
    "trim" => strings::trim,
    "ltrim" => strings::ltrim,
    "rtrim" => strings::rtrim,
    "explode" => strings::explode,
    "implode" => strings::implode,
    "sprintf" => strings::sprintf,
    "str_repeat" => strings::str_repeat,
    "substr_replace" => strings::substr_replace,
    "strtr" => strings::strtr,
    "rawurlencode" => strings::rawurlencode,
    "urlencode" => strings::urlencode,
    "array_key_exists" => arrays::array_key_exists,
    "key_exists" => arrays::array_key_exists,
    "in_array" => arrays::in_array,
    "array_search" => arrays::array_search,
    "array_keys" => arrays::array_keys,
    "array_values" => arrays::array_values,
    "array_merge" => arrays::array_merge,
    "array_slice" => arrays::array_slice,
    "array_push" => arrays::array_push,
    "array_pop" => arrays::array_pop,
    "array_shift" => arrays::array_shift,
    "array_flip" => arrays::array_flip,
    "array_reverse" => arrays::array_reverse,
    "array_is_list" => arrays::array_is_list,
    "count" => arrays::count,
    "is_array" => arrays::is_array,
    "mb_strlen" => strings::mb_strlen,
    "mb_substr" => strings::mb_substr,
    "mb_strpos" => strings::mb_strpos,
    "mb_strtolower" => strings::mb_strtolower,
    "mb_strtoupper" => strings::mb_strtoupper,
    "mb_check_encoding" => strings::mb_check_encoding,
    "mb_convert_encoding" => strings::mb_convert_encoding,
    "preg_match" => strings::preg_match,
    "preg_replace" => strings::preg_replace,
    "json_encode" => arrays::json_encode,
    "json_decode" => arrays::json_decode,
    // phera_ext_date::frameless
    "date" => dates::date,
    "gmdate" => dates::gmdate,
    "DateTimeInterface::format" => dates::format,
    "strtotime" => dates::strtotime,
    "time" => dates::time,
    "microtime" => dates::microtime,
    "mktime" => dates::mktime,
    "timezone_offset_get" => dates::timezone_offset_get,
    "DateTimeInterface::getTimestamp" => dates::get_timestamp,
    "DateTimeInterface::format('Y-m-d')" => dates::civil,
    // phera_ext_spl::frameless
    "spl_object_id" => reflection::spl_object_id,
    "spl_object_hash" => reflection::spl_object_hash,
    "class_parents" => reflection::class_parents,
    "class_implements" => reflection::class_implements,
    "class_uses" => reflection::class_uses,
    "iterator_to_array" => arrays::iterator_to_array,
    // phera_ext_reflection::frameless
    "ReflectionClass::getName" => reflection::class_name,
    "ReflectionClass::isInstantiable" => reflection::is_instantiable,
    "ReflectionClass::isAbstract" => reflection::class_is_abstract,
    "ReflectionClass::isInterface" => reflection::is_interface,
    "ReflectionClass::getConstructor" => reflection::get_constructor,
    "ReflectionMethod::getName" => reflection::method_name,
    "ReflectionMethod::isPublic" => reflection::is_public,
    "ReflectionMethod::isAbstract" => reflection::method_is_abstract,
    "ReflectionMethod::getParameters" => reflection::get_parameters,
    "ReflectionParameter::getName" => reflection::parameter_name,
    "ReflectionParameter::hasType" => reflection::has_type,
    "ReflectionParameter::isOptional" => reflection::is_optional,
    "ReflectionParameter::isDefaultValueAvailable" => reflection::is_default_value_available,
    "ReflectionParameter::allowsNull" => reflection::allows_null,
    // phera_ext_ctype::frameless
    "ctype_alnum" => strings::ctype_alnum,
    "ctype_alpha" => strings::ctype_alpha,
    "ctype_cntrl" => strings::ctype_cntrl,
    "ctype_digit" => strings::ctype_digit,
    "ctype_graph" => strings::ctype_graph,
    "ctype_lower" => strings::ctype_lower,
    "ctype_print" => strings::ctype_print,
    "ctype_punct" => strings::ctype_punct,
    "ctype_space" => strings::ctype_space,
    "ctype_upper" => strings::ctype_upper,
    "ctype_xdigit" => strings::ctype_xdigit,
    // phera_ext_hash::frameless
    "hash" => strings::hash,
    "hash_hmac" => strings::hash_hmac,
    "hash_equals" => strings::hash_equals,
};

/// The kernel with this name.
fn kernel(name: &str) -> Option<FramelessFn> {
    KERNELS
        .iter()
        .find(|(known, _)| *known == name)
        .map(|&(_, kernel)| kernel)
}

/// A method of an extension's class, by its number.
struct Method {
    /// `Class::method`, as PHP names it in errors.
    name: String,
    entry: MethodEntry,
}

/// The CLI's extensions as a host of the word VM.
pub struct RuntimeHost {
    registry: Arc<Registry>,
    kernels: HashMap<&'static str, FramelessFn>,
    methods: Vec<Method>,
    /// Each class with the number of its first method.
    classes: Vec<(ClassEntry, u32)>,
    /// Drives the built-ins that wait: files, processes, password hashes.
    executor: tokio::runtime::Runtime,
}

/// The classes of extensions that programs of the word VM can use.
const CLASSES: &[&str] = &[
    "DateError",
    "DateObjectError",
    "DateRangeError",
    "DateException",
    "DateInvalidTimeZoneException",
    "DateInvalidOperationException",
    "DateMalformedStringException",
    "DateMalformedIntervalStringException",
    "DateMalformedPeriodStringException",
    "DateTimeInterface",
    "DateTime",
    "DateTimeImmutable",
    "DateTimeZone",
    "DateInterval",
];

impl Default for RuntimeHost {
    fn default() -> Self {
        let registry = crate::native_registry::cli();
        let mut methods = Vec::new();
        let classes = CLASSES
            .iter()
            .filter_map(|name| registry.get_class(name))
            .map(|class| {
                let first = methods.len() as u32;
                methods.extend(class.methods.iter().map(|&entry| Method {
                    name: format!("{}::{}", class.name, entry.name),
                    entry,
                }));
                (*class, first)
            })
            .collect();
        Self {
            registry,
            executor: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the host can make an executor"),
            kernels: KERNELS.into_iter().collect(),
            methods,
            classes,
        }
    }
}

/// How a program ran on the word VM.
#[derive(Debug)]
pub struct WordRun {
    pub output: Vec<u8>,
    pub outcome: Outcome,
    /// Values that only a reference cycle kept alive at the end.
    pub leaked: usize,
}

impl RuntimeHost {
    /// Runs a compiled file to its end. The error names a feature of it that
    /// the word VM does not have; nothing ran then.
    pub fn run(&self, unit: &CompiledUnit) -> Result<WordRun, Unsupported> {
        self.run_with(self, unit)
    }

    /// Runs a file with built-ins that stand between it and this host: one
    /// that counts calls, for example, and passes them on.
    pub fn run_with(
        &self,
        host: &dyn WordHost,
        unit: &CompiledUnit,
    ) -> Result<WordRun, Unsupported> {
        let program = Program::link(unit, host)?;
        let mut vm = WordVm::new(&program);
        let _entered = self.executor.enter();
        let outcome = vm.execute();
        debug_assert_eq!(vm.heap.live_count(), 0, "a value was never released");
        Ok(WordRun {
            output: std::mem::take(&mut vm.output),
            outcome,
            leaked: vm.leaked,
        })
    }

    fn class(&self, class: &ClassEntry, first: u32) -> HostClass {
        let is_interface = class.kind == ClassKind::Interface;
        let is_instant = matches!(class.name, "DateTime" | "DateTimeImmutable");
        let methods = class
            .methods
            .iter()
            .zip(first..)
            .map(|(method, number)| HostMethodEntry {
                name: method.name,
                call: HostCall::Numbered(number),
                kernel: match (class.name, method.name) {
                    (_, "format") if is_instant => kernel("DateTimeInterface::format"),
                    (_, "getTimestamp") if is_instant => kernel("DateTimeInterface::getTimestamp"),
                    ("DateTimeZone", "getOffset") => kernel("timezone_offset_get"),
                    _ => None,
                },
                is_static: method.is_static,
            })
            .collect();
        HostClass {
            name: class.name,
            parent: class.parent,
            interfaces: class.interfaces,
            is_interface,
            properties: &[],
            constants: class.constants,
            methods,
        }
    }
}

/// Which parameters take a reference, one bit each.
fn references(parameters: &[Param]) -> u64 {
    let mut mask = 0;
    for (at, parameter) in parameters.iter().enumerate().take(64) {
        if parameter.requires_ref() {
            mask |= if parameter.variadic {
                u64::MAX << at
            } else {
                1 << at
            };
        }
    }
    mask
}

impl WordHost for RuntimeHost {
    fn function(&self, name: &str) -> Option<HostFunction> {
        let Some(entry) = self.registry.get_folded_function(name) else {
            // A few, such as `spl_object_id`, are functions of the VM and not
            // of an extension. What their kernel declines the VM answers.
            let at = KERNELS.iter().position(|(known, _)| *known == name)?;
            return Some(HostFunction {
                id: u32::MAX - at as u32,
                name: KERNELS[at].0,
                kernel: Some(KERNELS[at].1),
                parameters: 2,
                by_reference: 0,
            });
        };
        Some(HostFunction {
            id: entry.id.0,
            name: entry.name,
            kernel: self.kernels.get(entry.name).copied(),
            parameters: entry.max_args().map_or(u32::MAX, |most| most as u32),
            by_reference: references(entry.params),
        })
    }

    fn call(&self, vm: &mut WordVm<'_>, id: u32, args: &[WordVal]) -> Res<WordVal> {
        let Some(entry) = self.registry.function_at(phera_extension_api::NativeId(id)) else {
            return vm.refuse("this built-in");
        };
        if names::needs_the_runtime(entry.name) {
            return vm.refuse(&format!("{}()", entry.name));
        }
        if names::changes_text_settings(entry.name) && !args.is_empty() {
            host_state(vm).default_text = false;
        }
        context::call_function(self, vm, entry, args)
    }

    fn call_method(
        &self,
        vm: &mut WordVm<'_>,
        id: u32,
        this: WordVal,
        class: u32,
        args: &[WordVal],
    ) -> Res<WordVal> {
        let method = &self.methods[id as usize];
        context::call_method(self, vm, &method.name, &method.entry, this, class, args)
    }

    fn parameter_name(&self, id: u32, position: usize) -> Option<&str> {
        let entry = self
            .registry
            .function_at(phera_extension_api::NativeId(id))?;
        let parameters = entry.params;
        let parameter = parameters.get(position).or(parameters.last())?;
        (!parameter.variadic).then_some(parameter.name)
    }

    fn constant(&self, name: &str) -> Option<phera_value::Value> {
        self.registry
            .get_constant(name)
            .map(ConstantValue::to_value)
    }

    fn classes(&self) -> Vec<HostClass> {
        let of_extensions = self
            .classes
            .iter()
            .map(|(class, first)| self.class(class, *first));
        of_extensions.chain(reflection::classes()).collect()
    }

    fn signature(&self, class: &str, method: &str) -> Option<HostSignature> {
        let methods = self.registry.get_class(class)?.methods;
        let entry = methods
            .iter()
            .find(|entry| entry.name.eq_ignore_ascii_case(method))?;
        Some(HostSignature {
            parameters: entry.params,
            returns: entry.return_type,
        })
    }

    fn lacks_class(&self, name: &str) -> bool {
        self.registry.get_class(name).is_some()
            || self.registry.bundled_source(name).is_some()
            || names::is_core_class(name)
    }

    fn state(&self) -> Box<dyn std::any::Any> {
        Box::new(HostState {
            request: RequestState::default(),
            default_text: true,
        })
    }
}

/// The host's state of a run.
fn host_state<'v>(vm: &'v mut WordVm<'_>) -> &'v mut HostState {
    vm.host_state
        .downcast_mut()
        .expect("this host made the state")
}

/// Throws what an extension asked for.
fn raise(vm: &mut WordVm<'_>, error: NativeError) -> Res<WordVal> {
    let Ok((class, message, code, properties)) = error.into_exception_parts() else {
        return vm.refuse("an error of a built-in without an exception");
    };
    let message = match properties.get(&phera_value::ArrayKey::str("message")) {
        Some(message) => message.as_str_bytes().unwrap_or_default().to_vec(),
        None => message.into_bytes(),
    };
    let code = vm.from_value(&code)?;
    match vm.throw_named(class, &message, code) {
        Some(result) => result,
        None => vm.refuse(&format!("the exception {class}")),
    }
}
