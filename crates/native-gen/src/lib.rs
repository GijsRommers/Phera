//! `phera-native-gen`: deterministic bytecode-to-Safe-Rust AOT code generator.
//!
//! Takes compiled Phera [`CompiledUnit`]s (or an encoded [`phera_aot::AotImage`])
//! and emits `#![forbid(unsafe_code)]` Rust modules implementing
//! `pub fn registry() -> Arc<NativeAotRegistry>` and one
//! `fn phera_aot_u{unit}_f{ord}<const G: bool>(ctx: &mut NativeAotCtx<'_, '_, G>, _base: usize, resume: u32) -> CompiledExit`
//! per eligible PHP function.
//!
//! Every unhandled bytecode instruction and every runtime slow path falls back
//! cleanly to Phera's canonical interpreter via `CompiledExit::Interpret { ip }`,
//! guaranteeing 100% PHP 8.5 parity across every PHP program.

mod budget;
mod cfg;
mod direct_lower;
mod eligibility;
mod index;
mod lower;
mod project;
mod switches;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use phera_aot::{AotImage, ImageTarget};
use phera_bytecode::{CompiledUnit, Function};
pub use phera_vm::native_aot::NativeAbi;

pub use cfg::{BasicBlock, partition_blocks};
use direct_lower::DirectSet;
use index::{BodyRef, CallTargets, IndexedUnit, ProjectIndex};

pub use eligibility::{
    MAX_NATIVE_BLOCKS, MAX_NATIVE_REGISTERS, SkipReason, check_eligibility, is_eligible,
};
pub use lower::{LoweredFunction, LoweredUnit, LoweredUnitStats};
pub use project::{
    CrateEmitConfig, NativeLto, render_cargo_toml, render_generated_mod, render_main_rs,
};

/// Optional filter limiting native compilation to hot functions identified by
/// `(unit_source_hash, fn_ordinal)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum HotFilter {
    /// Compile every eligible function across all units.
    #[default]
    All,
    /// Compile only functions present in this set of `(unit_source_hash, fn_ordinal)`.
    Only(BTreeSet<([u8; 16], u32)>),
    /// Rank eligible profile entries by dynamic fetches per code byte.
    Budgeted(budget::Budget),
}

impl HotFilter {
    /// Maximum linked bytes of generated bodies, if requested.
    pub fn text_budget(&self) -> Option<u64> {
        match self {
            Self::Budgeted(plan) => Some(plan.bytes),
            _ => None,
        }
    }

    /// Whether `(source_hash, ordinal)` is a candidate under this filter.
    #[inline]
    pub fn includes(&self, source_hash: [u8; 16], ordinal: u32) -> bool {
        match self {
            Self::All => true,
            Self::Budgeted(plan) => plan.entries.contains_key(&(source_hash, ordinal)),
            Self::Only(set) => set.contains(&(source_hash, ordinal)),
        }
    }

    /// Parses a hot-function filter from JSON text.
    ///
    /// Accepts either a JSON array of entries or an object with a `"functions"`
    /// array, where each entry has:
    /// - `"source_hash"` (or `"unit_hash"`): 32-character hex string (BLAKE2b-128),
    /// - `"ordinal"` (or `"fn_ordinal"`): non-negative integer (`0` = `{main}`, `1..=N` = functions).
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| format!("invalid hot-filter JSON: {e}"))?;
        let items = match &value {
            serde_json::Value::Array(items) => items,
            serde_json::Value::Object(map) => map
                .get("functions")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(|| {
                    "hot-filter JSON object must contain a `functions` array".to_owned()
                })?,
            _ => {
                return Err(
                    "hot-filter JSON must be an array or an object with a `functions` array"
                        .to_owned(),
                );
            }
        };

        let mut budget = if let Some(bytes) = value.get("text_budget") {
            Some(budget::Budget {
                bytes: bytes
                    .as_u64()
                    .ok_or("text_budget must be a non-negative integer")?,
                limit: match value.get("max_functions") {
                    None => u64::MAX,
                    Some(n) => n
                        .as_u64()
                        .ok_or("max_functions must be a non-negative integer")?,
                },
                entries: Default::default(),
            })
        } else {
            None
        };
        let mut set = BTreeSet::new();
        for (idx, item) in items.iter().enumerate() {
            let obj = item
                .as_object()
                .ok_or_else(|| format!("hot-filter entry #{idx} must be a JSON object"))?;
            let hash_hex = obj
                .get("source_hash")
                .or_else(|| obj.get("unit_hash"))
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| {
                    format!("hot-filter entry #{idx} missing string `source_hash` / `unit_hash`")
                })?;
            let hash =
                parse_hex_16(hash_hex).map_err(|e| format!("hot-filter entry #{idx}: {e}"))?;
            let ordinal_u64 = obj
                .get("ordinal")
                .or_else(|| obj.get("fn_ordinal"))
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| {
                    format!("hot-filter entry #{idx} missing integer `ordinal` / `fn_ordinal`")
                })?;
            let ordinal = u32::try_from(ordinal_u64).map_err(|_| {
                format!("hot-filter entry #{idx}: ordinal {ordinal_u64} out of range")
            })?;
            if let Some(plan) = &mut budget {
                let ops = obj
                    .get("dynamic_ops")
                    .and_then(serde_json::Value::as_u64)
                    .ok_or_else(|| format!("hot-filter entry #{idx} needs integer dynamic_ops"))?;
                let measured = obj
                    .get("text_bytes")
                    .map(|v| {
                        v.as_u64().filter(|n| *n > 0).ok_or_else(|| {
                            format!("hot-filter entry #{idx} needs positive text_bytes")
                        })
                    })
                    .transpose()?;
                if plan
                    .entries
                    .insert((hash, ordinal), (ops, measured))
                    .is_some()
                {
                    return Err(format!("duplicate budgeted hot-filter entry #{idx}"));
                }
            } else {
                set.insert((hash, ordinal));
            }
        }

        Ok(budget.map_or(Self::Only(set), Self::Budgeted))
    }

    /// Reads and parses a hot-function JSON filter from disk.
    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read hot-filter `{}`: {e}", path.display()))?;
        Self::from_json_str(&text)
    }
}

/// Summary statistics from a native code-generation pass.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NativeGenStats {
    pub units_scanned: usize,
    pub units_emitted: usize,
    pub functions_compiled: usize,
    pub functions_skipped_ineligible: usize,
    pub functions_skipped_filtered: usize,
    pub lowered_instructions: usize,
    pub fallback_instructions: usize,
    /// Calls that call the generated body they are expected to reach
    /// directly, in the same file or another one.
    pub known_calls: usize,
    /// `switch` statements dispatched with one `match`.
    pub switches: usize,
    /// Functions that also got a direct form: Rust locals on the Rust
    /// stack, Rust arguments, a Rust return value.
    pub direct_functions: usize,
    /// Calls that try their callee's direct form first.
    pub direct_calls: usize,
    /// Eligible functions left to the interpreter by [`NativeBodies`].
    pub functions_skipped_bodies: usize,
    /// The bodies kept ([`NativeBodies::Auto`] resolved).
    pub bodies: NativeBodies,
}

/// Complete output of [`generate_units`].
#[derive(Debug, Clone)]
pub struct GeneratedNativeCode {
    pub abi: NativeAbi,
    pub units: Vec<LoweredUnit>,
    pub mod_rs: String,
    pub stats: NativeGenStats,
}

/// Which functions get a generated body.
///
/// A canonical body runs a PHP function on Phera's frames and registers,
/// one out-of-line `NativeAotCtx` helper call per instruction; it pays off
/// as the *caller* of direct forms (a loop calling small methods without a
/// frame each time) and costs instruction-cache room everywhere else. A
/// direct form runs on Rust locals and needs a (compact) canonical body only
/// as its entry from `Machine::run`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NativeBodies {
    /// [`NativeBodies::All`] while the selected functions have at most
    /// [`NativeBodies::AUTO_BUDGET`] bytecode instructions, else
    /// [`NativeBodies::Direct`].
    #[default]
    Auto,
    /// Every eligible function: canonical bodies for all, direct forms
    /// where they qualify.
    All,
    /// Functions with a direct form, and functions whose canonical body
    /// calls a direct form; the interpreter runs every other function.
    Callers,
    /// Only functions with a direct form.
    Direct,
}

impl NativeBodies {
    /// The bytecode instructions [`NativeBodies::Auto`] gives canonical
    /// bodies to: at roughly 80 bytes of machine code per instruction,
    /// well under a core's L2 cache. Past it, the canonical bodies of a
    /// large program (a framework's request path) cost more in
    /// instruction-cache misses than they save over the interpreter, and
    /// only direct forms pay off.
    pub const AUTO_BUDGET: usize = 8192;

    /// Parses `auto`, `all`, `callers` or `direct`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "all" => Some(Self::All),
            "callers" => Some(Self::Callers),
            "direct" => Some(Self::Direct),
            _ => None,
        }
    }

    /// The choice for selected functions of `instructions` bytecode
    /// instructions in all: never [`NativeBodies::Auto`].
    pub fn resolve(self, instructions: usize) -> Self {
        match self {
            Self::Auto if instructions <= Self::AUTO_BUDGET => Self::All,
            Self::Auto => Self::Direct,
            chosen => chosen,
        }
    }

    /// The flag value naming this choice.
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::All => "all",
            Self::Callers => "callers",
            Self::Direct => "direct",
        }
    }
}

/// Generates deterministic safe-Rust native AOT modules from a slice of
/// compiled PHP units, with a body for every eligible function
/// ([`NativeBodies::All`]).
pub fn generate_units(
    units: &[&CompiledUnit],
    abi: NativeAbi,
    filter: &HotFilter,
) -> GeneratedNativeCode {
    generate_units_with(units, abi, filter, NativeBodies::All)
}

/// A unit to emit: its bytecode, source hash and the functions it compiles.
type SelectedUnit<'a> = (&'a CompiledUnit, [u8; 16], Vec<(u32, &'a Function)>);

/// [`generate_units`] keeping the bodies `bodies` selects.
pub fn generate_units_with(
    units: &[&CompiledUnit],
    abi: NativeAbi,
    filter: &HotFilter,
    bodies: NativeBodies,
) -> GeneratedNativeCode {
    let mut seen_hashes = BTreeSet::new();
    let mut stats = NativeGenStats::default();

    // First the functions each unit compiles, so that every unit knows the
    // bodies of all the others before any is lowered.
    let mut emitted: Vec<SelectedUnit<'_>> = Vec::new();
    for &unit in units {
        stats.units_scanned += 1;
        let Some(source_hash) = unit.source_hash else {
            continue;
        };
        if !seen_hashes.insert(source_hash) {
            continue;
        }

        let mut selected = Vec::new();
        // Ordinal 0: unit top-level `{main}`; ordinals 1..=N:
        // `unit.functions[ordinal - 1]`.
        let candidates = std::iter::once(&unit.main).chain(&unit.functions);
        for (ordinal, func) in (0u32..).zip(candidates) {
            if !is_eligible(func, ordinal) {
                stats.functions_skipped_ineligible += 1;
            } else if filter.includes(source_hash, ordinal) {
                selected.push((ordinal, func));
            } else {
                stats.functions_skipped_filtered += 1;
            }
        }
        if !selected.is_empty() {
            emitted.push((unit, source_hash, selected));
        }
    }

    let canonical_only = matches!(filter, HotFilter::Budgeted(_))
        && matches!(bodies, NativeBodies::Auto | NativeBodies::All);
    if let HotFilter::Budgeted(plan) = filter {
        stats.functions_skipped_filtered += plan.select(&mut emitted);
    }
    let bodies = if canonical_only {
        NativeBodies::All
    } else {
        bodies
    };
    let bodies = bodies.resolve(
        emitted
            .iter()
            .flat_map(|(_, _, selected)| selected)
            .map(|(_, function)| function.instructions.len())
            .sum(),
    );
    stats.bodies = bodies;

    // Which bodies are kept depends on the direct forms, and the direct
    // forms on the bodies the index knows: drop the bodies `bodies` leaves
    // out and plan again, until nothing more is dropped.
    let mut compiled: Vec<Vec<u32>> = emitted
        .iter()
        .map(|(_, _, selected)| selected.iter().map(|&(ordinal, _)| ordinal).collect())
        .collect();
    let before: usize = compiled.iter().map(Vec::len).sum();
    let (index, direct) = loop {
        let (index, direct) = plan_direct(&emitted, &compiled, canonical_only);
        if bodies == NativeBodies::All {
            break (index, direct);
        }
        let kept: Vec<Vec<u32>> = emitted
            .iter()
            .zip(&compiled)
            .enumerate()
            .map(|(unit_index, ((unit, _, selected), ordinals))| {
                selected
                    .iter()
                    .filter(|&&(ordinal, function)| {
                        ordinals.binary_search(&ordinal).is_ok()
                            && keeps_body(
                                bodies,
                                (&index, &direct),
                                (unit_index, unit),
                                (ordinal, function),
                            )
                    })
                    .map(|&(ordinal, _)| ordinal)
                    .collect()
            })
            .collect();
        if kept == compiled {
            break (index, direct);
        }
        compiled = kept;
    };
    stats.functions_skipped_bodies = before - compiled.iter().map(Vec::len).sum::<usize>();

    let mut lowered_units = Vec::with_capacity(emitted.len());
    for (unit_index, ((unit, source_hash, selected), ordinals)) in
        emitted.iter().zip(&compiled).enumerate()
    {
        let selected: Vec<(u32, &Function)> = selected
            .iter()
            .copied()
            .filter(|(ordinal, _)| ordinals.binary_search(ordinal).is_ok())
            .collect();
        let lowered = lower::lower_unit(
            unit_index,
            *source_hash,
            unit,
            &selected,
            &index,
            &direct,
            canonical_only,
        );
        if lowered.functions.is_empty() {
            // Every body of the file was left to the interpreter; the other
            // modules name units by index, so the rest keep theirs.
            continue;
        }
        stats.units_emitted += 1;
        stats.functions_compiled += lowered.functions.len();
        stats.lowered_instructions += lowered.stats.lowered_instructions;
        stats.fallback_instructions += lowered.stats.fallback_instructions;
        stats.known_calls += lowered.stats.known_calls;
        stats.switches += lowered.stats.switches;
        stats.direct_functions += lowered.stats.direct_functions;
        stats.direct_calls += lowered.stats.direct_calls;
        lowered_units.push(lowered);
    }

    let mod_rs = render_generated_mod(abi, &lowered_units, false);
    GeneratedNativeCode {
        abi,
        units: lowered_units,
        mod_rs,
        stats,
    }
}

/// The index of the bodies `compiled` names (per unit of `emitted`) and the
/// direct forms planned with it.
fn plan_direct<'a>(
    emitted: &[SelectedUnit<'a>],
    compiled: &[Vec<u32>],
    canonical_only: bool,
) -> (ProjectIndex, DirectSet) {
    let indexed: Vec<IndexedUnit<'_>> = emitted
        .iter()
        .zip(compiled)
        .enumerate()
        .map(|(unit_index, ((unit, _, _), compiled))| IndexedUnit {
            unit_index,
            unit,
            compiled,
        })
        .collect();
    let index = ProjectIndex::build(&indexed);
    if canonical_only {
        // A restartable direct form can disable itself and leave the
        // entire frame interpreted. Charge and emit just the resumable body.
        return (index, DirectSet::default());
    }

    // Which functions also get a direct form: those that qualify on their
    // own and whose callees all have one too.
    let mut shapes = std::collections::HashMap::new();
    for (unit_index, ((unit, _, selected), compiled)) in emitted.iter().zip(compiled).enumerate() {
        for &(ordinal, function) in selected {
            if compiled.binary_search(&ordinal).is_err() {
                continue;
            }
            let body = BodyRef {
                unit: unit_index,
                ordinal,
            };
            let targets = CallTargets::find(&index, unit, function, index.class_of(body));
            if let Some(shape) =
                direct_lower::analyze(unit_index, unit, function, ordinal, &targets)
            {
                shapes.insert((unit_index, ordinal), (shape, function, *unit));
            } else if direct_lower::explaining() {
                eprintln!(
                    "EXPLAIN\t{}\t{}\tNOSHAPE {}",
                    unit.file,
                    function.name,
                    direct_lower::noshape_reason(function)
                );
            }
        }
    }
    (index, DirectSet::build(shapes))
}

/// Whether function `ordinal` of unit `unit_index` keeps its body under
/// `bodies`: it has a direct form, or (for [`NativeBodies::Callers`]) one of
/// its calls is expected to reach a direct form.
fn keeps_body(
    bodies: NativeBodies,
    (index, direct): (&ProjectIndex, &DirectSet),
    (unit_index, unit): (usize, &CompiledUnit),
    (ordinal, function): (u32, &Function),
) -> bool {
    let body = BodyRef {
        unit: unit_index,
        ordinal,
    };
    match bodies {
        NativeBodies::All | NativeBodies::Auto => true,
        _ if direct.get(body).is_some() => true,
        NativeBodies::Direct => false,
        NativeBodies::Callers => {
            let targets = CallTargets::find(index, unit, function, index.class_of(body));
            function.instructions.iter().enumerate().any(|(ip, inst)| {
                let callee = match *inst {
                    phera_bytecode::Instruction::CallDirect {
                        function: callee, ..
                    } => callee.0.checked_add(1).map(|ordinal| BodyRef {
                        unit: unit_index,
                        ordinal,
                    }),
                    _ => targets.at(ip as u32),
                };
                callee.is_some_and(|callee| direct.get(callee).is_some())
            })
        }
    }
}

/// Decodes units for `target` from an [`AotImage`] (`.phb`) and generates
/// deterministic safe-Rust native AOT modules for a runtime with `abi`.
pub fn generate_from_image(
    image: &AotImage,
    target: ImageTarget,
    abi: NativeAbi,
    filter: &HotFilter,
) -> Result<GeneratedNativeCode, String> {
    let mut decoded = Vec::new();
    for file in image.files() {
        let unit_id = match target {
            ImageTarget::Web => file.unit_web,
            ImageTarget::Cli => file.unit_cli,
        };
        if let Some(id) = unit_id {
            let unit = image
                .load_unit(id)
                .map_err(|e| format!("failed to decode unit `{}`: {e}", file.relative_path))?;
            decoded.push(unit);
        }
    }
    let refs: Vec<&CompiledUnit> = decoded.iter().map(std::sync::Arc::as_ref).collect();
    Ok(generate_units(&refs, abi, filter))
}

/// Generates and writes a complete standalone Cargo crate to `output_dir`.
pub fn emit_crate(
    output_dir: &Path,
    config: &CrateEmitConfig,
    units: &[&CompiledUnit],
    abi: NativeAbi,
    filter: &HotFilter,
) -> Result<GeneratedNativeCode, String> {
    let generated = generate_units_with(units, abi, filter, config.bodies);
    project::write_crate_dir(output_dir, config, abi, &generated.units)?;
    Ok(generated)
}

fn parse_hex_16(hex: &str) -> Result<[u8; 16], String> {
    let trimmed = hex.trim().strip_prefix("0x").unwrap_or(hex.trim());
    if trimmed.len() != 32 {
        return Err(format!(
            "expected 32 hex chars for BLAKE2b-128 hash, got {} chars (`{hex}`)",
            trimmed.len()
        ));
    }
    let mut out = [0u8; 16];
    for (i, slot) in out.iter_mut().enumerate() {
        let byte_str = &trimmed[i * 2..i * 2 + 2];
        *slot = u8::from_str_radix(byte_str, 16)
            .map_err(|_| format!("invalid hex byte `{byte_str}` in `{hex}`"))?;
    }
    Ok(out)
}
