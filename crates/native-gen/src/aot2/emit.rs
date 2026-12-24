//! A generated module together with the tables a VM links it by.
//!
//! The bodies name constants, classes and functions by program-wide numbers.
//! [`phera_vm::aot2::ProgramTables`] says which file and which index each
//! number stands for, and what the VM has to check before it may run them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use phera_bytecode::facts::{
    ClassBound, DeclUniqueness, FunctionRef, ProgramFacts, SoundType, UnitRef,
};
use phera_bytecode::{CompiledUnit, SymbolId};
use phera_compiler::lower_word_unit;
use phera_vm::aot2::often_declines;

use super::{Aot2Config, Aot2Module, Aot2Program, Aot2Unit, Native, generate, lower};
use crate::HotEntry;

/// What a build knows, in the order of [`ProgramFacts::units`].
pub struct Build<'a> {
    pub units: &'a [&'a CompiledUnit],
    pub facts: &'a ProgramFacts,
    /// The natives generated code may name. The frameless ones come first.
    pub natives: Vec<Native>,
    /// The lowercase names of every function the runtime has built in.
    pub builtins: &'a BTreeSet<String>,
    /// The profile. Functions outside it get no body. `None`: every function
    /// may have one.
    pub hot: Option<&'a [HotEntry]>,
    pub budget: u32,
    /// The functions Tier 2 has a kernel for, by file and place in it.
    pub kernels: Vec<Vec<usize>>,
    /// Also compile what is expected to lose, to test it.
    pub everything: bool,
}

pub struct Emitted {
    /// `aot2.rs` of the generated crate.
    pub source: String,
    /// Source hash and ordinal of every function with a body.
    pub compiled: BTreeSet<([u8; 16], u32)>,
    pub module: Aot2Module,
    /// The functions of the profile that cannot have a body, most called
    /// first: the calls, the name and the reason.
    pub missing: Vec<(u64, String, String)>,
    /// The functions and loops the generator wrote wrong, which the
    /// interpreter runs instead: [`Aot2Module::broken`], by name.
    pub broken: Vec<String>,
}

/// Generates the AOT 2.0 module of a build, or `None` when no function gets
/// a body.
pub fn emit(build: &Build<'_>) -> Option<Emitted> {
    let hashes: Vec<[u8; 16]> = build
        .units
        .iter()
        .map(|unit| unit.source_hash)
        .collect::<Option<_>>()?;
    let unit_facts: Vec<_> = build
        .units
        .iter()
        .map(|unit| unit.facts.as_deref())
        .collect::<Option<_>>()?;
    // A file's number is sixteen bits wide in the VM.
    if build.units.len() != build.facts.units.len() || build.units.len() > usize::from(u16::MAX) {
        return None;
    }
    let frameless: BTreeSet<&str> = build
        .natives
        .iter()
        .filter(|native| native.frameless && !often_declines(&native.name))
        .map(|native| native.name.as_str())
        .collect();
    let words: Vec<_> = build
        .units
        .iter()
        .map(|unit| {
            let natives = symbols(unit, build.facts, |name| frameless.contains(name));
            let builtins = symbols(unit, build.facts, |name| build.builtins.contains(name));
            lower_word_unit(unit, 0, &natives, &builtins)
        })
        .collect();
    let program = Aot2Program {
        units: build
            .units
            .iter()
            .zip(&words)
            .zip(unit_facts)
            .map(|((unit, words), facts)| Aot2Unit { unit, words, facts })
            .collect(),
        facts: build.facts,
    };
    let by_hash: BTreeMap<[u8; 16], u32> = hashes.iter().copied().zip(0..).collect();
    let mut calls = BTreeMap::new();
    let mut steps = BTreeMap::new();
    let mut in_classes = BTreeMap::new();
    for entry in build.hot.into_iter().flatten() {
        let (hash, function) = entry.at;
        let Some(&unit) = by_hash.get(&hash) else {
            continue;
        };
        let function = FunctionRef {
            unit: UnitRef(unit),
            function,
        };
        calls.insert(function, entry.calls.max(1));
        steps.insert(function, entry.steps);
        if !entry.classes.is_empty() {
            let classes = entry.classes.iter();
            let classes = classes.map(|(name, calls)| (name.to_ascii_lowercase(), *calls));
            in_classes.insert(function, classes.collect());
        }
    }
    let config = Aot2Config {
        natives: build.natives.clone(),
        builtins: build.builtins.clone(),
        budget: build.budget,
        calls,
        steps,
        in_classes,
        everything: build.everything,
        kernels: (0..)
            .zip(&build.kernels)
            .flat_map(|(unit, functions)| {
                functions.iter().map(move |&index| FunctionRef {
                    unit: UnitRef(unit),
                    function: 1 + index as u32,
                })
            })
            .collect(),
        abi_path: "phera_vm::aot2::abi".to_owned(),
        host_checks_names: true,
        ..Aot2Config::default()
    };
    if build.hot.is_some() && config.calls.is_empty() {
        return None;
    }
    let module = generate(&program, &config);
    if module.bodies.is_empty() && module.loops.is_empty() {
        return None;
    }
    let mut source = format!(
        "#![allow(dead_code, unused_assignments, unused_imports, unused_labels, unused_mut, unused_parens, unused_variables)]\n{}",
        module.source
    );
    render_tables(&mut source, build, &hashes, &module);
    let compiled = module
        .bodies
        .iter()
        // A trait method can still run in a class without a copy.
        .filter_map(|body| {
            let hash = hashes.get(body.function.unit.0 as usize)?;
            Some((*hash, body.function.function))
        })
        .collect();
    let has_copy: BTreeSet<FunctionRef> = module
        .bodies
        .iter()
        .filter_map(|body| module.source_of(body.function))
        .collect();
    let mut missing: Vec<_> = module
        .skipped
        .iter()
        .filter(|(function, _)| !has_copy.contains(function))
        // Why the copies of a trait method have none says more.
        .filter(|(_, reason)| *reason != lower::SkipReason::TraitMethod)
        .filter_map(|&(function, reason)| {
            let function = module.source_of(function).unwrap_or(function);
            let weight = *config.calls.get(&function)?;
            let unit = build.units.get(function.unit.0 as usize)?;
            let f = &unit.functions[function.function as usize - 1];
            let reason = match reason {
                lower::SkipReason::Unsupported(pc) => {
                    format!("stops at {pc}: {:?}", f.instructions.get(pc as usize))
                }
                reason => format!("{reason:?}"),
            };
            Some((weight, f.name.clone(), reason))
        })
        .collect();
    missing.sort_by_key(|&(weight, ..)| std::cmp::Reverse(weight));
    let broken = module
        .broken
        .iter()
        .map(|&(function, start)| {
            let function = module.source_of(function).unwrap_or(function);
            let unit = build.units.get(function.unit.0 as usize);
            let name = match function.function {
                0 => unit.map(|unit| format!("{{main}} of {}", unit.file)),
                index => unit
                    .and_then(|unit| unit.functions.get(index as usize - 1))
                    .map(|f| f.name.clone()),
            };
            let name = name.unwrap_or_else(|| format!("{function:?}"));
            match start {
                Some(pc) => format!("{name}, the loop at instruction {pc}"),
                None => name,
            }
        })
        .collect();
    Some(Emitted {
        missing,
        broken,
        source,
        compiled,
        module,
    })
}

/// Whether the program has a function of this name.
fn is_declared(facts: &ProgramFacts, name: &str) -> bool {
    let name = name.trim_start_matches('\\').to_ascii_lowercase();
    let functions = &facts.functions;
    functions
        .binary_search_by(|(declared, ..)| declared.as_ref().cmp(&name))
        .is_ok_and(|index| functions[index].1 != DeclUniqueness::Native)
}

/// The symbols that mean a built-in function `wanted` names, as far as the
/// program goes.
fn symbols(
    unit: &CompiledUnit,
    facts: &ProgramFacts,
    wanted: impl Fn(&str) -> bool,
) -> Vec<SymbolId> {
    (0..unit.symbols.len() as u32)
        .map(SymbolId)
        .filter(|id| {
            let symbol = &unit.symbols[id.index()];
            let name = symbol.fallback.as_ref().unwrap_or(&symbol.name);
            wanted(&name.to_ascii_lowercase()) && !is_declared(facts, &symbol.name)
        })
        .collect()
}

fn render_tables(out: &mut String, build: &Build<'_>, hashes: &[[u8; 16]], module: &Aot2Module) {
    let row = |hash: [u8; 16], numbers: [u32; 6]| {
        let [constants, names, symbols, types, functions, sites] = numbers;
        format!(
            "UnitRow {{ hash: {hash:?}, constants: {constants}, names: {names}, symbols: {symbols}, types: {types}, functions: {functions}, sites: {sites} }}"
        )
    };
    let layout = &module.layout;
    out.push_str(
        "\nuse phera_vm::aot2::{ClassRow, ClosureRow, CopyRow, LoopRow, ProgramTables, UnitRow, Wanted};\nuse phera_vm::Vm;\n\n",
    );
    out.push_str("pub static TABLES: ProgramTables = ProgramTables {\n    units: &[\n");
    let firsts = |unit: usize| {
        [
            layout.constants[unit],
            layout.names[unit],
            layout.symbols[unit],
            layout.types[unit],
            layout.functions[unit],
            layout.sites[unit],
        ]
    };
    for (unit, &hash) in hashes.iter().enumerate() {
        let _ = writeln!(out, "        {},", row(hash, firsts(unit)));
    }
    let _ = writeln!(
        out,
        "    ],\n    totals: {},\n    sites: {},\n    classes: &[",
        row([0; 16], firsts(hashes.len())),
        layout.copy_sites.last().copied().unwrap_or(0)
    );
    for ((number, class), slots) in (0..).zip(&build.facts.classes).zip(&module.slots) {
        let place = match class.decl {
            DeclUniqueness::Unique { unit, .. } => {
                let facts = build.units[unit.0 as usize].facts.as_deref();
                facts
                    .and_then(|facts| facts.classes.iter().position(|class| class.0 == number))
                    .map(|class| (unit.0, class as u32))
            }
            _ => None,
        };
        let (unit, at) = place.unwrap_or((u32::MAX, 0));
        let _ = writeln!(
            out,
            "        ClassRow {{ name: {:?}, unit: {unit}, class: {at}, layout: {slots} }},",
            class.name
        );
    }
    out.push_str("    ],\n    copies: &[\n");
    // A copy that runs in the interpreter has a row when a body calls it.
    let mut copies: Vec<_> = module
        .bodies
        .iter()
        .map(|body| &body.function)
        .chain(&module.named)
        .filter(|&&function| module.source_of(function).is_some())
        .map(|&function| {
            let copy = module.copies[function.function as usize];
            let source = layout.function_id(copy.source);
            let sites = match module.named.contains(&function) {
                true => u32::MAX,
                false => layout.copy_sites[function.function as usize],
            };
            (copy.class.0, source, layout.function_id(function), sites)
        })
        .collect();
    copies.sort_unstable();
    for (class, source, function, sites) in copies {
        let _ = writeln!(
            out,
            "        CopyRow {{ class: {class}, source: {source}, function: {function}, sites: {sites} }},"
        );
    }
    out.push_str("    ],\n    functions: &[\n");
    for (name, decl, _) in &build.facts.functions {
        if let DeclUniqueness::Unique { unit, .. } = decl {
            let _ = writeln!(out, "        ({name:?}, {}),", unit.0);
        }
    }
    out.push_str("    ],\n    fallbacks: &[\n");
    // `App\strlen()` means the global function until somebody declares it.
    // The VM looks at the names that bodies use.
    let fallbacks: BTreeSet<String> = build
        .units
        .iter()
        .zip(layout.symbols.windows(2))
        .filter(|(_, range)| range[0] != range[1])
        .flat_map(|(unit, _)| &unit.symbols)
        .filter(|symbol| symbol.fallback.is_some())
        .map(|symbol| symbol.name.trim_start_matches('\\').to_ascii_lowercase())
        .collect();
    for name in fallbacks
        .iter()
        .filter(|name| !is_declared(build.facts, name))
    {
        let _ = writeln!(out, "        {name:?},");
    }
    out.push_str("    ],\n    natives: &[\n");
    for native in build.natives.iter().take_while(|native| native.frameless) {
        let _ = writeln!(out, "        {:?},", native.name);
    }
    out.push_str("    ],\n    entries: &[\n");
    for body in &module.bodies {
        let _ = writeln!(
            out,
            "        ({}, {:?}, {}::<Vm>),",
            body.func_id,
            body.name,
            lower::body_name(body.function)
        );
    }
    out.push_str("    ],\n    observers: &[");
    let observers = module.bodies.iter().filter(|body| body.observes);
    let mut observers: Vec<u32> = observers.map(|body| body.func_id).collect();
    observers.sort_unstable();
    for (index, function) in observers.iter().enumerate() {
        let gap = if index % 16 == 0 { "\n        " } else { " " };
        let _ = write!(out, "{gap}{function},");
    }
    out.push_str("\n    ],\n    loops: &[\n");
    for body in &module.loops {
        let _ = writeln!(
            out,
            "        LoopRow {{ function: {}, pc: {}, wants: &[{}], entry: {}::<Vm> }},",
            body.func_id,
            body.pc,
            wanted(&body.wants),
            lower::loop_name(body.function, body.pc)
        );
    }
    out.push_str("    ],\n    wants: &[\n");
    for (function, wants) in &module.wants {
        let _ = writeln!(out, "        ({function}, &[{}]),", wanted(wants));
    }
    let _ = write!(out, "    ],\n    collectors: &{:?}", module.collectors);
    out.push_str(",\n    closures: &[\n");
    for (function, scope, is_static, references) in &module.closures {
        let scope = scope.map(|class| class.0);
        let _ = writeln!(
            out,
            "        ClosureRow {{ function: {function}, scope: {scope:?}, is_static: {is_static}, references: {references:#x} }},"
        );
    }
    out.push_str("    ],\n};\n");
}

fn wanted(wants: &[(usize, SoundType)]) -> String {
    let wants = wants.iter().map(|&(slot, ty)| {
        let class = match ty.class {
            ClassBound::Exact(class) => format!("Some((true, {}))", class.0),
            ClassBound::Within(class) => format!("Some((false, {}))", class.0),
            _ => "None".to_owned(),
        };
        format!(
            "Wanted {{ slot: {slot}, mask: {:#x}, class: {class} }}",
            ty.mask.0
        )
    });
    wants.collect::<Vec<_>>().join(", ")
}
