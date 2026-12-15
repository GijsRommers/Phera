//! AOT 2.0: hot PHP functions as compact safe Rust, for the whole program.
//!
//! The first generator spelled out the interpreter's work in every body, on
//! values that own what they point at. Most of the machine code was
//! destructor calls, a body took kilobytes, and one `catch` or regex call
//! sent the function back to the interpreter. Here a value is one `Copy` word
//! ([`abi::Aot2Val`]), types come from [`ProgramFacts`], and everything rare
//! leaves through one shared exit.
//!
//! ```text
//! WordFunction + ProgramFacts
//!   -> flow      steps, calls under construction, blocks, liveness
//!   -> resolve   what names, properties and method calls mean
//!   -> lower     one function as Rust text
//!   -> budget    which functions fit in the instruction cache together
//! ```
//!
//! The generated module is plain text that only needs [`ABI_SOURCE`] (or a
//! module that re-exports the same items) and an [`abi::Aot2Runtime`].
//!
//! # What a body may assume
//!
//! Declared types, which PHP enforces; facts whose assumptions the audit says
//! hold; and what the body has tested itself. Never a doc comment, and never
//! what a profile saw.

pub mod abi;
pub mod budget;
mod flow;
mod lower;
mod resolve;
pub mod verify;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use phera_bytecode::CompiledUnit;
use phera_bytecode::facts::{FunctionRef, ProgramFacts, SoundMask, UnitBuildFacts, UnitRef};
use phera_bytecode::word_op::WordUnit;

use budget::{Candidates, HelperSet, HelperSizes, Selection};
pub use lower::SkipReason;
use lower::{Body, Compiled, CompiledSet, Lowered, Mode};
pub use resolve::ProgramLayout;
use resolve::World;

/// The text of [`abi`], for a build that compiles generated code on its own.
pub const ABI_SOURCE: &str = include_str!("abi.rs");

/// One compiled file with its word operations and facts, in the order of
/// [`ProgramFacts::units`].
pub struct Aot2Unit<'a> {
    pub unit: &'a CompiledUnit,
    pub words: &'a WordUnit<'a>,
    pub facts: &'a UnitBuildFacts,
}

/// The whole program.
pub struct Aot2Program<'a> {
    pub units: Vec<Aot2Unit<'a>>,
    pub facts: &'a ProgramFacts,
}

/// A built-in function as the hosting runtime offers it. Its place in
/// [`Aot2Config::natives`] is the number generated code calls it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Native {
    /// Lowercase.
    pub name: String,
    /// Callable without a frame: it runs no PHP code, reads no call stack,
    /// and declines instead of warning or throwing.
    pub frameless: bool,
    /// Bit `i`: parameter `i` is by reference.
    pub references: u32,
    /// What it can answer, `NONE` when that is not known.
    pub returns: SoundMask,
}

#[derive(Debug, Clone)]
pub struct Aot2Config {
    pub natives: Vec<Native>,
    /// For the bodies and the shared helpers they call, together.
    pub budget: u32,
    /// Instructions the interpreter fetched per function in a profile. Empty:
    /// every function counts as often as it is long.
    pub fetches: BTreeMap<FunctionRef, u64>,
    /// Sizes in the previous link, where there was one.
    pub measured: Vec<verify::Symbol>,
    /// The path generated code imports the ABI from.
    pub abi_path: String,
}

impl Default for Aot2Config {
    fn default() -> Self {
        Self {
            natives: Vec::new(),
            budget: budget::DEFAULT_BUDGET,
            fetches: BTreeMap::new(),
            measured: Vec::new(),
            abi_path: "super::abi".to_owned(),
        }
    }
}

/// One function that got a body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aot2Body {
    pub function: FunctionRef,
    /// The dense number frames carry.
    pub func_id: u32,
    pub name: String,
    pub words: usize,
    pub sites: usize,
    /// What the budget charged for it.
    pub bytes: u32,
    /// Its callers announce themselves on the shadow stack.
    pub observes: bool,
}

#[derive(Debug, Clone)]
pub struct Aot2Module {
    /// A Rust module, starting with the import of the ABI.
    pub source: String,
    pub bodies: Vec<Aot2Body>,
    pub skipped: Vec<(FunctionRef, SkipReason)>,
    pub selection: Selection,
    /// The numbering the runtime needs to understand the module's indices.
    pub layout: ProgramLayout,
}

/// Compiles the functions the budget has room for.
pub fn generate(program: &Aot2Program<'_>, config: &Aot2Config) -> Aot2Module {
    let world = World::new(program, config);
    let functions = all_functions(program);
    let leaves: BTreeSet<FunctionRef> = functions
        .iter()
        .copied()
        .filter(|&function| lower::is_leaf(&world, function))
        .filter(|&function| {
            Body::lower(&world, config, &CompiledSet::new(), function, Mode::Leaf).is_ok()
        })
        .collect();

    // As if everything had a body, to see what each one would take.
    let everything = compiled_set(&leaves, functions.iter().copied(), &BTreeSet::new());
    let mut skipped = Vec::new();
    let mut drafts = Vec::new();
    for &function in &functions {
        match Body::lower(&world, config, &everything, function, Mode::Body) {
            Ok(lowered) => drafts.push((function, lowered)),
            Err(reason) => skipped.push((function, reason)),
        }
    }
    let measured = verify::body_sizes(&config.measured);
    let mut charged = BTreeMap::new();
    let mut candidates = Candidates::default();
    for (function, lowered) in &drafts {
        let fetches = if config.fetches.is_empty() {
            lowered.words as u64
        } else {
            config.fetches.get(function).copied().unwrap_or(0)
        };
        let bytes = measured
            .get(&(function.unit.0, function.function))
            .copied()
            .unwrap_or(budget::estimated_bytes(lowered.words));
        charged.insert(*function, bytes);
        candidates.push(fetches, bytes, HelperSet::used_by(&lowered.source));
    }
    let sizes = HelperSizes::new(|name| verify::helper_size(&config.measured, name));
    let mut selection = budget::select(&candidates, &sizes, config.budget);

    // The drafts called each other directly. Where the budget left a callee
    // out, its callers need the helper that runs it in the interpreter, so
    // what counts in the end is the code as it is written.
    let code = loop {
        let chosen = selection.chosen.iter().map(|&index| drafts[index].0);
        let code = Code::lower(&world, config, &leaves, chosen);
        selection.charge(code.helpers(), &sizes);
        if selection.total() <= config.budget || selection.chosen.is_empty() {
            break code;
        }
        selection.drop_last(&candidates);
    };
    let source = code.render(config, &world.layout);
    let Code {
        bodies: lowered,
        observers,
        ..
    } = code;

    let bodies = lowered
        .iter()
        .map(|(&function, body)| Aot2Body {
            function,
            func_id: world.layout.function_id(function),
            name: world
                .function(function)
                .map_or_else(String::new, |(_, f)| f.name.clone()),
            words: body.words,
            sites: body.sites,
            bytes: charged[&function],
            observes: observers.contains(&function),
        })
        .collect();
    Aot2Module {
        source,
        bodies,
        skipped,
        selection,
        layout: world.layout.clone(),
    }
}

/// The chosen functions as they are written into the module.
struct Code {
    /// The inline forms the bodies contain.
    leaves: Vec<Lowered>,
    bodies: BTreeMap<FunctionRef, Lowered>,
    observers: BTreeSet<FunctionRef>,
}

impl Code {
    fn lower(
        world: &World<'_>,
        config: &Aot2Config,
        leaves: &BTreeSet<FunctionRef>,
        chosen: impl Iterator<Item = FunctionRef> + Clone,
    ) -> Self {
        // Who calls whom is settled now, and with it who needs a frame.
        let quiet = compiled_set(leaves, chosen.clone(), &BTreeSet::new());
        let observers = observers(&lower_all(world, config, &quiet, chosen.clone()));
        let compiled = compiled_set(leaves, chosen.clone(), &observers);
        let bodies = lower_all(world, config, &compiled, chosen);
        let inlined: BTreeSet<FunctionRef> = bodies
            .values()
            .flat_map(|body| body.leaves.iter().copied())
            .collect();
        let leaves = inlined
            .into_iter()
            .filter_map(|leaf| Body::lower(world, config, &compiled, leaf, Mode::Leaf).ok())
            .collect();
        Self {
            leaves,
            bodies,
            observers,
        }
    }

    fn sources(&self) -> impl Iterator<Item = &str> {
        let code = self.leaves.iter().chain(self.bodies.values());
        code.map(|lowered| lowered.source.as_str())
    }

    fn helpers(&self) -> HelperSet {
        self.sources().fold(HelperSet::default(), |set, source| {
            set.union(HelperSet::used_by(source))
        })
    }

    fn render(&self, config: &Aot2Config, layout: &ProgramLayout) -> String {
        let mut text = String::from("// Generated by phera-native-gen (AOT 2.0). Do not edit.\n\n");
        let _ = writeln!(text, "use {}::*;\n", config.abi_path);
        for source in self.sources() {
            text.push_str(source);
            text.push('\n');
        }
        render_registry(&mut text, layout, &self.bodies);
        text
    }
}

/// Every function but `{main}`, whose variables the whole program can reach
/// by name, and the code of constant expressions, which runs once.
fn all_functions(program: &Aot2Program<'_>) -> Vec<FunctionRef> {
    program
        .units
        .iter()
        .enumerate()
        .flat_map(|(unit, code)| {
            let functions = code.unit.functions.iter().enumerate();
            functions
                .filter(|(_, function)| function.name != "{initializer}")
                .map(move |(index, _)| FunctionRef {
                    unit: UnitRef(unit as u32),
                    function: 1 + index as u32,
                })
        })
        .collect()
}

fn compiled_set(
    leaves: &BTreeSet<FunctionRef>,
    bodies: impl Iterator<Item = FunctionRef>,
    observers: &BTreeSet<FunctionRef>,
) -> CompiledSet {
    let mut set: CompiledSet = leaves
        .iter()
        .map(|&leaf| {
            let inline = Compiled {
                leaf: true,
                ..Compiled::default()
            };
            (leaf, inline)
        })
        .collect();
    for body in bodies {
        let entry = set.entry(body).or_default();
        entry.body = true;
        entry.observes = observers.contains(&body);
    }
    set
}

/// A body in the set that fails here failed in the first pass as well, where
/// it was left out, so nothing is lost silently.
fn lower_all(
    world: &World<'_>,
    config: &Aot2Config,
    compiled: &CompiledSet,
    functions: impl Iterator<Item = FunctionRef>,
) -> BTreeMap<FunctionRef, Lowered> {
    functions
        .filter_map(|function| {
            let lowered = Body::lower(world, config, compiled, function, Mode::Body);
            debug_assert!(lowered.is_ok(), "{function:?}: {:?}", lowered.err());
            Some((function, lowered.ok()?))
        })
        .collect()
}

/// The functions during which something can look at the call stack. Recursion
/// counts too: the shadow stack is what bounds the native one.
fn observers(bodies: &BTreeMap<FunctionRef, Lowered>) -> BTreeSet<FunctionRef> {
    bodies
        .keys()
        .copied()
        .filter(|&start| {
            let mut seen = BTreeSet::new();
            let mut open = vec![start];
            while let Some(function) = open.pop() {
                let Some(body) = bodies.get(&function) else {
                    return true;
                };
                if body.slow_calls || body.callees.contains(&start) {
                    return true;
                }
                open.extend(
                    body.callees
                        .iter()
                        .copied()
                        .filter(|&next| seen.insert(next)),
                );
            }
            false
        })
        .collect()
}

/// A flat table, ascending by function number: the host copies the entries
/// into its own function table once.
fn render_registry(
    source: &mut String,
    layout: &ProgramLayout,
    bodies: &BTreeMap<FunctionRef, Lowered>,
) {
    let _ = write!(
        source,
        "pub type Aot2Entry<R> = fn(&mut R, u32, &[Aot2Val]) -> Aot2Exit;\n\n\
         /// Every compiled function: its dense number and its entry.\n\
         pub fn registry<R: Aot2Runtime>() -> [(u32, Aot2Entry<R>); {}] {{\n    [\n",
        bodies.len()
    );
    for &function in bodies.keys() {
        let _ = writeln!(
            source,
            "        ({}, {}::<R>),",
            layout.function_id(function),
            lower::body_name(function)
        );
    }
    source.push_str("    ]\n}\n");
}
