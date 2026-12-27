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

pub mod aot2;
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
    CrateEmitConfig, NativeLto, SOURCES_LINK, render_cargo_toml, render_generated_mod,
    render_main_rs,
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
    /// What the filter selects, without the functions of this set: they have
    /// an AOT 2.0 body.
    Except(Box<HotFilter>, BTreeSet<([u8; 16], u32)>),
}

impl HotFilter {
    /// Whether `(source_hash, ordinal)` should be compiled under this filter.
    #[inline]
    pub fn includes(&self, source_hash: [u8; 16], ordinal: u32) -> bool {
        match self {
            Self::All => true,
            Self::Only(set) => set.contains(&(source_hash, ordinal)),
            Self::Except(filter, set) => {
                !set.contains(&(source_hash, ordinal)) && filter.includes(source_hash, ordinal)
            }
        }
    }

    /// Parses a hot-function filter from JSON text.
    ///
    /// Accepts either a JSON array of entries or an object with a `"functions"`
    /// array, where each entry has:
    /// - `"source_hash"` (or `"unit_hash"`): 32-character hex string (BLAKE2b-128),
    /// - `"ordinal"` (or `"fn_ordinal"`): non-negative integer (`0` = `{main}`, `1..=N` = functions).
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        let entries = hot_entries(text)?;
        Ok(Self::Only(
            entries.into_iter().map(|entry| entry.at).collect(),
        ))
    }

    /// Reads and parses a hot-function JSON filter from disk.
    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("cannot read hot-filter `{}`: {e}", path.display()))?;
        Self::from_json_str(&text)
    }
}

/// One function of a hot profile (`--record-hot`) or hand-written filter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotEntry {
    /// Source hash and ordinal.
    pub at: ([u8; 16], u32),
    /// How often it was called; one when the file does not say.
    pub calls: u64,
    /// How many of its instructions ran; zero when the file does not say.
    pub steps: u64,
    /// For a trait's method: how often it was called in each class.
    pub classes: Vec<(String, u64)>,
}

/// The entries of a hot-function JSON document (see
/// [`HotFilter::from_json_str`]).
pub fn hot_entries(text: &str) -> Result<Vec<HotEntry>, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("invalid hot-filter JSON: {e}"))?;
    let items = match &value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::Object(map) => map
            .get("functions")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| "hot-filter JSON object must contain a `functions` array".to_owned())?,
        _ => {
            return Err(
                "hot-filter JSON must be an array or an object with a `functions` array".to_owned(),
            );
        }
    };

    let mut entries = Vec::with_capacity(items.len());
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
        let hash = parse_hex_16(hash_hex).map_err(|e| format!("hot-filter entry #{idx}: {e}"))?;
        let ordinal_u64 = obj
            .get("ordinal")
            .or_else(|| obj.get("fn_ordinal"))
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                format!("hot-filter entry #{idx} missing integer `ordinal` / `fn_ordinal`")
            })?;
        let ordinal = u32::try_from(ordinal_u64)
            .map_err(|_| format!("hot-filter entry #{idx}: ordinal {ordinal_u64} out of range"))?;
        let count = |key: &str| obj.get(key).and_then(serde_json::Value::as_u64);
        entries.push(HotEntry {
            at: (hash, ordinal),
            calls: count("calls").unwrap_or(1),
            steps: count("steps").unwrap_or(0),
            classes: obj
                .get("classes")
                .and_then(serde_json::Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(class, calls)| Some((class.clone(), calls.as_u64()?)))
                .collect(),
        });
    }
    Ok(entries)
}

/// The JSON document [`hot_entries`] reads these entries from.
pub fn hot_document(entries: &[HotEntry]) -> String {
    let functions: Vec<_> = entries
        .iter()
        .map(|entry| {
            let hash: String = entry
                .at
                .0
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            let classes: serde_json::Map<_, _> = entry
                .classes
                .iter()
                .map(|(class, calls)| (class.clone(), (*calls).into()))
                .collect();
            serde_json::json!({
                "source_hash": hash,
                "ordinal": entry.at.1,
                "calls": entry.calls,
                "steps": entry.steps,
                "classes": classes,
            })
        })
        .collect();
    let mut text = serde_json::json!({ "functions": functions }).to_string();
    text.push('\n');
    text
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
    /// [`NativeBodies::AUTO_BUDGET`] bytecode instructions,
    /// [`NativeBodies::Direct`] while they have at most
    /// [`NativeBodies::DIRECT_BUDGET`], else [`NativeBodies::Whole`].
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
    /// None of these: only the whole-program bodies, which are chosen before
    /// and have a budget of their own.
    Whole,
}

impl NativeBodies {
    /// The bytecode instructions [`NativeBodies::Auto`] gives canonical
    /// bodies to: at roughly 80 bytes of machine code per instruction,
    /// well under a core's L2 cache. Past it, the canonical bodies of a
    /// large program (a framework's request path) cost more in
    /// instruction-cache misses than they save over the interpreter, and
    /// only direct forms pay off.
    pub const AUTO_BUDGET: usize = 8192;

    /// The bytecode instructions [`NativeBodies::Auto`] looks for direct
    /// forms in. Without a recording, everything a framework brings along is
    /// selected: 13,000 direct forms in a Laravel application, nearly all of
    /// them for code that never runs. The compiler needed more than 6 GB for
    /// them.
    pub const DIRECT_BUDGET: usize = 256 * 1024;

    /// Parses `auto`, `all`, `callers`, `direct` or `whole`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "auto" => Some(Self::Auto),
            "all" => Some(Self::All),
            "callers" => Some(Self::Callers),
            "direct" => Some(Self::Direct),
            "whole" => Some(Self::Whole),
            _ => None,
        }
    }

    /// The choice for selected functions of `instructions` bytecode
    /// instructions in all: never [`NativeBodies::Auto`].
    pub fn resolve(self, instructions: usize) -> Self {
        match self {
            Self::Auto if instructions <= Self::AUTO_BUDGET => Self::All,
            Self::Auto if instructions <= Self::DIRECT_BUDGET => Self::Direct,
            Self::Auto => Self::Whole,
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
            Self::Whole => "whole-program",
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
    if bodies == NativeBodies::Whole {
        // Nothing to plan, and planning a framework takes a minute.
        compiled.iter_mut().for_each(Vec::clear);
    }
    let (index, direct) = loop {
        let (index, direct) = plan_direct(&emitted, &compiled);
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
        let lowered = lower::lower_unit(unit_index, *source_hash, unit, &selected, &index, &direct);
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

    let mod_rs = render_generated_mod(abi, &lowered_units, false, false);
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
        NativeBodies::Whole => false,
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
