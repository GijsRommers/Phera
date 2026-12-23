//! AOT `.phb` image integration for [`crate::Runtime`]: deterministic ABI
//! fingerprinting, native inventory extraction, and build-time compilation using
//! the runtime's exact extension registry.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use phera_aot::{AotImage, ImageError, ImageTarget};
use phera_bytecode::CompiledUnit;
use phera_extension_api::{ConstantValue, NativeFn, Registry};
use phera_vm::native_aot::{NativeAbi, NativeAotRegistry};

use crate::cache::{FileMode, compile_unit_with_registry};
use crate::native_registry;

static CLI_FINGERPRINT: LazyLock<[u8; 16]> =
    LazyLock::new(|| registry_fingerprint(&native_registry::cli()));
static WEB_FINGERPRINT: LazyLock<[u8; 16]> =
    LazyLock::new(|| registry_fingerprint(&native_registry::web()));

static COMBINED_ABI_HASH: LazyLock<[u8; 16]> = LazyLock::new(|| {
    let mut state = blake2b_simd::Params::new().hash_length(16).to_state();
    state.update(b"phera-runtime-registries-v1\0");
    state.update(&*WEB_FINGERPRINT);
    state.update(&*CLI_FINGERPRINT);
    let mut combined = [0u8; 16];
    combined.copy_from_slice(state.finalize().as_bytes());
    phera_aot::runtime_abi_hash(combined)
});

/// Computes a deterministic 16-byte fingerprint of one [`Registry`]'s exact
/// extension modules, function signatures/handler kinds, classes, and constants.
///
/// Every entry is visited in registration order, which is deterministic and is
/// also the order native ids are handed out in, so a reordering is an ABI change
/// as well. The fields are written into one byte buffer and hashed once: a
/// native binary computes this at startup, where thousands of tiny hash
/// updates after sorting cost more than a millisecond.
pub fn registry_fingerprint(registry: &Registry) -> [u8; 16] {
    let mut out = Fingerprint(Vec::with_capacity(256 * 1024));
    out.bytes(b"phera-registry-v2\0");
    out.text(phera_extension_api::PHP_VERSION);

    out.count(registry.extensions().count());
    for ext in registry.extensions() {
        out.text(ext);
    }

    out.count(registry.functions().count());
    for func in registry.functions() {
        out.text(func.name);
        let handler_tag: u8 = match func.handler {
            NativeFn::Sync(_) => 0,
            NativeFn::Async(_) => 1,
            NativeFn::DeprecatedSync(_) => 2,
            NativeFn::DeprecatedAsync(_) => 3,
            NativeFn::Lean(_) => 4,
        };
        out.bytes(&[
            handler_tag,
            u8::from(registry.sync_selector(func.name).is_some()),
        ]);
        out.count(func.params.len());
        for param in func.params {
            out.text(param.name);
            out.text(param.ty.name());
            let flags = u8::from(param.by_ref)
                | (u8::from(param.variadic) << 1)
                | (u8::from(param.optional) << 2)
                | (u8::from(param.nullable) << 3);
            out.bytes(&[flags]);
        }
    }
    out.count(registry.two_argument_functions().count());
    for func in registry.two_argument_functions() {
        out.text(func.name);
    }

    out.count(registry.classes().count());
    for class in registry.classes() {
        out.text(class.name);
        out.text(class.parent.unwrap_or(""));
        out.count(class.interfaces.len());
        for iface in class.interfaces {
            out.text(iface);
        }
    }

    out.count(registry.constant_entries_in_order().count());
    for (name, value, deprecated) in registry.constant_entries_in_order() {
        out.text(name);
        out.bytes(&[u8::from(deprecated.is_some())]);
        // The path of the running binary: `phera build` writes the hash into
        // another binary, and either may be moved.
        if name == "PHP_BINARY" {
            continue;
        }
        match value {
            ConstantValue::Null => out.bytes(&[0]),
            ConstantValue::Bool(v) => out.bytes(&[1, u8::from(*v)]),
            ConstantValue::Int(v) => {
                out.bytes(&[2]);
                out.bytes(&v.to_le_bytes());
            }
            ConstantValue::Float(v) => {
                out.bytes(&[3]);
                out.bytes(&v.to_bits().to_le_bytes());
            }
            ConstantValue::String(s) => {
                out.bytes(&[4]);
                out.text(s);
            }
            ConstantValue::EmptyArray => out.bytes(&[5]),
        }
    }

    // The fingerprint only has to tell registries apart, not resist an
    // attacker, so a fast 128-bit hash does: blake2b took 0.3 ms here.
    xxhash_rust::xxh3::xxh3_128(&out.0).to_le_bytes()
}

/// The byte buffer [`registry_fingerprint`] hashes in one go.
struct Fingerprint(Vec<u8>);

impl Fingerprint {
    fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    /// A string followed by a NUL, so neighbouring strings cannot run together.
    fn text(&mut self, text: &str) {
        self.0.extend_from_slice(text.as_bytes());
        self.0.push(0);
    }

    fn count(&mut self, count: usize) {
        self.0.extend_from_slice(&(count as u32).to_le_bytes());
    }
}

/// The runtime ABI hash expected by this Phera binary for `.phb` images.
pub fn runtime_abi_hash() -> [u8; 16] {
    *COMBINED_ABI_HASH
}

/// The runtime ABI hash of one built-in inventory, which a native registry
/// must carry for `target` ([`NativeAbi`]). Only that inventory is loaded and
/// fingerprinted, once per process.
pub fn native_abi_hash(target: ImageTarget) -> [u8; 16] {
    static CLI: LazyLock<[u8; 16]> =
        LazyLock::new(|| phera_aot::runtime_abi_hash(*CLI_FINGERPRINT));
    static WEB: LazyLock<[u8; 16]> =
        LazyLock::new(|| phera_aot::runtime_abi_hash(*WEB_FINGERPRINT));
    match target {
        ImageTarget::Cli => *CLI,
        ImageTarget::Web => *WEB,
    }
}

/// Both inventories' ABI hashes, which `phera build` writes into the
/// generated registry.
pub fn native_abi() -> NativeAbi {
    NativeAbi {
        cli: native_abi_hash(ImageTarget::Cli),
        web: native_abi_hash(ImageTarget::Web),
    }
}

/// Whether `registry` was generated against this runtime's `target` inventory.
pub fn native_abi_matches(registry: &NativeAotRegistry, target: ImageTarget) -> bool {
    let abi = registry.abi();
    let expected = match target {
        ImageTarget::Cli => abi.cli,
        ImageTarget::Web => abi.web,
    };
    expected == native_abi_hash(target)
}

/// Opens and ABI-verifies a `.phb` image from disk against this binary's runtime.
pub fn open_image(path: &Path) -> Result<Arc<AotImage>, ImageError> {
    AotImage::open(path, Some(runtime_abi_hash()))
}

/// Native and runtime-shipped inventory for `phera build` closed-world analysis.
#[derive(Debug, Clone)]
pub struct NativeInventory {
    pub functions: BTreeSet<String>,
    pub classes: BTreeSet<String>,
    /// Lowercased parent/interface edges for native classes and bundled PHP
    /// adapter/runtime classes (e.g. `Phera\Symfony\Runtime`).
    pub supertypes: BTreeMap<String, Vec<String>>,
}

/// The native functions of `target` as AOT 2.0 code may call them.
pub fn native_facts(target: ImageTarget) -> Vec<phera_vm::aot2::NativeFacts> {
    let registry = match target {
        ImageTarget::Web => native_registry::web(),
        ImageTarget::Cli => native_registry::cli(),
    };
    phera_vm::aot2::native_facts(&registry)
}

/// Returns the lowercased native functions, classes, and hierarchy edges
/// (including runtime-shipped bundled PHP classes) registered for `target`.
pub fn native_inventory(target: ImageTarget) -> NativeInventory {
    let (registry, mode) = match target {
        ImageTarget::Web => (native_registry::web(), FileMode::Web),
        ImageTarget::Cli => (native_registry::cli(), FileMode::Cli),
    };
    let mut functions: BTreeSet<String> = registry
        .functions()
        .map(|entry| entry.name.to_ascii_lowercase())
        .collect();
    // Engine intrinsics handled directly by the VM without extension registration.
    for intrinsic in [
        "array_map",
        "is_callable",
        "call_user_func",
        "call_user_func_array",
        "get_defined_vars",
        "compact",
        "extract",
        "define",
        "defined",
        "constant",
        "function_exists",
        "func_num_args",
        "func_get_args",
        "func_get_arg",
        "error_reporting",
        "set_error_handler",
        "restore_error_handler",
        "set_exception_handler",
        "restore_exception_handler",
        "get_error_handler",
        "get_exception_handler",
        "trigger_error",
        "user_error",
        "clone",
        "phera\\snapshot",
        "get_class",
        "get_called_class",
        "get_parent_class",
        "class_exists",
        "interface_exists",
        "trait_exists",
        "enum_exists",
        "class_alias",
        "is_a",
        "is_subclass_of",
        "method_exists",
        "property_exists",
        "get_class_methods",
        "get_class_vars",
        "get_object_vars",
        "get_declared_classes",
        "get_declared_interfaces",
        "get_declared_traits",
        "spl_autoload_register",
        "spl_autoload_unregister",
        "spl_autoload_functions",
        "spl_autoload_call",
        "ob_start",
        "ob_clean",
        "ob_end_clean",
        "ob_end_flush",
        "ob_flush",
        "ob_get_clean",
        "ob_get_contents",
        "ob_get_flush",
        "ob_get_length",
        "ob_get_level",
        "ob_get_status",
        "ob_list_handlers",
        "gc_enable",
        "gc_disable",
        "gc_enabled",
        "gc_collect_cycles",
        "gc_status",
        "extension_loaded",
        "get_loaded_extensions",
        "get_extension_funcs",
        "get_defined_functions",
        "get_defined_constants",
        "phpversion",
        "assert",
    ] {
        if phera_vm::is_intrinsic_function(intrinsic) {
            functions.insert(intrinsic.to_owned());
        }
    }
    let mut classes: BTreeSet<String> = BTreeSet::new();
    let mut supertypes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in registry.classes() {
        let lower = entry.name.to_ascii_lowercase();
        classes.insert(lower.clone());
        let mut parents = Vec::new();
        if let Some(parent) = entry.parent {
            parents.push(parent.to_ascii_lowercase());
        }
        for iface in entry.interfaces {
            parents.push(iface.to_ascii_lowercase());
        }
        if !parents.is_empty() {
            parents.sort();
            parents.dedup();
            supertypes.insert(lower, parents);
        }
    }
    // Include bundled PHP classes shipped in the Phera binary (such as
    // `Phera\Symfony\Runtime extends Symfony\Component\Runtime\SymfonyRuntime`)
    // so closed-world hierarchy analysis never marks runtime-subclassed types
    // as EFFECTIVELY_FINAL.
    for bundled in registry.bundled_sources() {
        let unit =
            compile_unit_with_registry(&registry, mode, bundled.source.as_bytes(), bundled.file)
                .unwrap_or_else(|error| {
                    panic!(
                        "shipped bundled PHP source `{}` failed to compile: {}",
                        bundled.file, error.message
                    )
                });
        for class in &unit.classes {
            if class.kind == phera_bytecode::ClassKind::Anonymous {
                continue;
            }
            let lower = class.name.to_ascii_lowercase();
            classes.insert(lower.clone());
            let mut parents = Vec::new();
            if let Some(parent) = class.parent
                && let Some(sym) = unit.symbols.get(parent.index())
            {
                parents.push(sym.name.to_ascii_lowercase());
            }
            for iface in &class.interfaces {
                if let Some(sym) = unit.symbols.get(iface.index()) {
                    parents.push(sym.name.to_ascii_lowercase());
                }
            }
            if !parents.is_empty() {
                let slot = supertypes.entry(lower).or_default();
                slot.extend(parents);
                slot.sort();
                slot.dedup();
            }
        }
    }
    NativeInventory {
        functions,
        classes,
        supertypes,
    }
}

/// Compiles PHP source bytes using the exact native function inventory and
/// constant-folding rules for `target` (`Web` or `Cli`).
pub fn compile_bytes_for_target(
    source: &[u8],
    file: &str,
    target: ImageTarget,
) -> Result<CompiledUnit, phera_compiler::CompileError> {
    let (registry, mode) = match target {
        ImageTarget::Web => (native_registry::web(), FileMode::Web),
        ImageTarget::Cli => (native_registry::cli(), FileMode::Cli),
    };
    compile_unit_with_registry(&registry, mode, source, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A native binary runs from another path than the `phera` that built it.
    #[test]
    fn the_fingerprint_does_not_depend_on_where_the_binary_is() {
        let at = |path: &'static str| {
            let mut registry = Registry::default();
            registry.constant("PHP_BINARY", path);
            registry_fingerprint(&registry)
        };
        assert_eq!(at("/usr/bin/phera"), at("/srv/app"));
    }

    #[test]
    fn native_inventory_includes_shipped_symfony_runtime_subclass() {
        let inv = native_inventory(ImageTarget::Web);
        assert!(inv.classes.contains("phera\\symfony\\runtime"));
        let parents = inv
            .supertypes
            .get("phera\\symfony\\runtime")
            .expect("Phera\\Symfony\\Runtime must declare its SymfonyRuntime parent");
        assert!(
            parents
                .iter()
                .any(|p| p == "symfony\\component\\runtime\\symfonyruntime"),
            "unexpected parents: {parents:?}"
        );
    }
}
