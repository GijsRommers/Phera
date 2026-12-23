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

pub use phera_vm::aot2::{ABI_SOURCE, abi};
pub mod budget;
mod classes;
pub mod emit;
mod flow;
mod guesses;
mod lower;
mod resolve;
pub mod verify;
mod worth;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use phera_bytecode::CompiledUnit;
use phera_bytecode::facts::{
    ClassRef, FunctionRef, ProgramFacts, SoundMask, SoundType, UnitBuildFacts, UnitRef,
};
use phera_bytecode::word_op::WordUnit;

use budget::{Candidates, HelperSet, HelperSizes, Selection};
pub use classes::TraitCopy;
use guesses::{Guesses, Sent};
pub use lower::SkipReason;
use lower::{Body, Compiled, CompiledSet, Lowered, Mode};
pub use resolve::ProgramLayout;
use resolve::World;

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
    /// What the arguments of a frameless call can be so that it answers,
    /// unless the values themselves are unusual.
    pub accepts: [SoundMask; 3],
}

#[derive(Debug, Clone)]
pub struct Aot2Config {
    pub natives: Vec<Native>,
    /// The lowercase names of every function the runtime has built in.
    pub builtins: BTreeSet<String>,
    /// For the bodies and the shared helpers they call, together.
    pub budget: u32,
    /// How often each function was called in a profile. Functions outside it
    /// get no body. Empty: there is no profile.
    pub calls: BTreeMap<FunctionRef, u64>,
    /// How many instructions of each function ran in the profile, if it says.
    pub steps: BTreeMap<FunctionRef, u64>,
    /// How often a trait's method was called in each class that uses it, if
    /// the profile says.
    pub in_classes: BTreeMap<FunctionRef, BTreeMap<String, u64>>,
    /// The functions the runtime has a faster interpreter for
    /// ([`phera_vm::aot2::kernel_functions`]).
    pub kernels: BTreeSet<FunctionRef>,
    /// Also compile what is expected to lose ([`worth`]).
    pub everything: bool,
    /// Sizes in the previous link, where there was one.
    pub measured: Vec<verify::Symbol>,
    /// The path generated code imports the ABI from.
    pub abi_path: String,
    /// The host runs no body once a class or function name of the program
    /// means something else, so names count as settled in a hybrid build
    /// too. Classes the build does not know may still extend its own.
    pub host_checks_names: bool,
}

impl Default for Aot2Config {
    fn default() -> Self {
        Self {
            natives: Vec::new(),
            builtins: BTreeSet::new(),
            budget: budget::DEFAULT_BUDGET,
            calls: BTreeMap::new(),
            steps: BTreeMap::new(),
            in_classes: BTreeMap::new(),
            everything: false,
            kernels: BTreeSet::new(),
            measured: Vec::new(),
            abi_path: "super::abi".to_owned(),
            host_checks_names: false,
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
    /// The bodies, and the loops by their first instruction, whose code the
    /// generator wrote wrong ([`SkipReason::LabelOutOfScope`]). The
    /// interpreter runs them; the build warns.
    pub broken: Vec<(FunctionRef, Option<u32>)>,
    pub selection: Selection,
    /// The numbering the runtime needs to understand the module's indices.
    pub layout: ProgramLayout,
    /// The methods classes got from traits, by `FunctionRef::function`.
    pub copies: Vec<TraitCopy>,
    /// By dense class number: the instance property slots in one number (see
    /// [`phera_vm::aot2::layout_hash`]), zero where they are not known.
    pub slots: Vec<u64>,
    /// Functions without a body that bodies call by their number.
    pub named: BTreeSet<FunctionRef>,
    /// The bodies that start at a loop, ascending by function and place.
    pub loops: Vec<Aot2Loop>,
    /// What a body takes its parameters to be beyond what they declare, by
    /// its dense number, ascending.
    pub wants: Vec<(u32, Vec<(usize, SoundType)>)>,
    /// The variadic ones whose callers can collect the last arguments
    /// ([`lower::collects`]), ascending.
    pub collectors: Vec<u32>,
    /// The bodies that are functions of closures, ascending: the number, the
    /// class around the expression, whether there is no `$this`, and which
    /// values are references.
    pub closures: Vec<(u32, Option<ClassRef>, bool, u64)>,
}

/// A body the interpreter can go on in when it comes to a loop's start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aot2Loop {
    pub function: FunctionRef,
    pub func_id: u32,
    /// The instruction the loop goes back to.
    pub pc: u32,
    /// The registers it takes over, with what they must be.
    pub wants: Vec<(usize, SoundType)>,
    /// What the budget charged for it.
    pub bytes: u32,
}

impl Aot2Module {
    /// The trait method a function is the copy of, if it is one.
    pub fn source_of(&self, function: FunctionRef) -> Option<FunctionRef> {
        let is_copy = function.unit.0 as usize + 1 == self.layout.functions.len();
        is_copy.then(|| self.copies[function.function as usize].source)
    }
}

/// Compiles the functions the budget has room for.
pub fn generate(program: &Aot2Program<'_>, config: &Aot2Config) -> Aot2Module {
    let mut world = World::new(program, config);
    let mut functions = all_functions(program);
    functions.extend(shared_copies(&world, config));
    let mut round = 0;
    let (leaves, everything, mut drafts, skipped) = loop {
        let leaves = leaves_of(&world, config, &functions);
        // As if everything had a body, to see what each one would take.
        let everything = compiled_set(&leaves, functions.iter().copied(), &BTreeSet::new());
        let mut skipped = Vec::new();
        let mut drafts = Vec::new();
        for &function in &functions {
            match Body::lower(&world, config, &everything, function, Mode::Body) {
                Ok(lowered) => drafts.push(((function, None), lowered)),
                Err(reason) => skipped.push((function, reason)),
            }
        }
        if !config.host_checks_names || round == guesses::ROUNDS {
            break (leaves, everything, drafts, skipped);
        }
        let guesses = guess(&world, config, &everything, &drafts, round);
        if guesses == world.guesses {
            break (leaves, everything, drafts, skipped);
        }
        world.guesses = guesses;
        round += 1;
    };
    let mut broken: Vec<Place> = skipped
        .iter()
        .filter(|(_, reason)| *reason == SkipReason::LabelOutOfScope)
        .map(|&(function, _)| (function, None))
        .collect();
    for place in loop_places(&world, config, &functions) {
        match lower_place(&world, config, &everything, place) {
            Ok(lowered) => drafts.push((place, lowered)),
            Err(SkipReason::LabelOutOfScope) => broken.push(place),
            Err(_) => {}
        }
    }
    let measured = verify::body_sizes(&config.measured);
    let mut charged = BTreeMap::new();
    let mut candidates = Candidates::default();
    let gains = Gains::new(&world, config, &drafts);
    let all: Vec<usize> = (0..drafts.len()).collect();
    let mut expected = vec![0; drafts.len()];
    for (index, gain) in gains.of(&all) {
        expected[index] = gain;
    }
    for ((place, lowered), gain) in drafts.iter().zip(expected) {
        let (function, start) = *place;
        let bytes = measured
            .get(&(function.unit.0, function.function))
            .copied()
            .filter(|_| start.is_none())
            .unwrap_or(budget::estimated_bytes(lowered.words));
        charged.insert(*place, bytes);
        candidates.push(gain, bytes, HelperSet::used_by(&lowered.source));
    }
    let sizes = HelperSizes::new(|name| verify::helper_size(&config.measured, name));
    let mut selection = budget::select(&candidates, &sizes, config.budget);
    // What the budget left out makes crossings of calls that were none.
    let kept: BTreeSet<usize> = gains
        .of(&selection.chosen)
        .map(|(index, _)| index)
        .collect();
    selection.retain(&candidates, |index| kept.contains(&index));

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
    // The runtime has a table entry for every number, so only files with code
    // here get any. That changes the numbers, hence the second time.
    let used = code.functions();
    world.layout = ProgramLayout::new(program, world.copies(), Some((&used, &code.quoted())));
    let chosen = selection.chosen.iter().map(|&index| drafts[index].0);
    let code = Code::lower(&world, config, &leaves, chosen);
    let source = code.render(config, &world.layout);
    let Code {
        bodies: lowered,
        loops,
        observers,
        ..
    } = code;

    let named = lowered
        .values()
        .chain(loops.values())
        .flat_map(|body| &body.named)
        .filter(|&function| !lowered.contains_key(function))
        .copied()
        .collect();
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
            bytes: charged[&(function, None)],
            observes: observers.contains(&function),
        })
        .collect();
    let wants = lowered
        .keys()
        .map(|&function| {
            let wants = lower::guessed(&world, function);
            (world.layout.function_id(function), wants)
        })
        .filter(|(_, wants)| !wants.is_empty())
        .collect();
    let collectors = lowered
        .keys()
        .filter(|&&function| lower::collects(&world, function))
        .map(|&function| world.layout.function_id(function))
        .collect();
    let closures = lowered
        .keys()
        .filter(|&&function| world.is_closure(function))
        .map(|&function| {
            let scope = world.owner(function).map(|(class, _)| class);
            let number = world.layout.function_id(function);
            let f = world.function(function).map(|(_, f)| f);
            let references = f.map_or(0, |f| world.references(function, f));
            (number, scope, world.is_static(function), references)
        })
        .collect();
    Aot2Module {
        source,
        wants,
        collectors,
        closures,
        bodies,
        skipped,
        broken,
        selection,
        copies: world.copies().to_vec(),
        slots: (0..program.facts.classes.len() as u32)
            .map(|class| {
                let slots = world.linked(ClassRef(class)).slots.as_ref();
                slots.map_or(0, |slots| {
                    phera_vm::aot2::layout_hash(slots.iter().map(|slot| &*slot.key))
                })
            })
            .collect(),
        layout: world.layout.clone(),
        named,
        loops: loops
            .into_iter()
            .map(|((function, pc), body)| Aot2Loop {
                function,
                func_id: world.layout.function_id(function),
                pc,
                wants: body.wants,
                bytes: charged[&(function, Some(pc))],
            })
            .collect(),
    }
}

fn leaves_of(
    world: &World<'_>,
    config: &Aot2Config,
    functions: &[FunctionRef],
) -> BTreeSet<FunctionRef> {
    let none = CompiledSet::new();
    let is_leaf = |&function: &FunctionRef| {
        lower::is_leaf(world, function)
            && Body::lower(world, config, &none, function, Mode::Leaf).is_ok()
    };
    functions.iter().copied().filter(is_leaf).collect()
}

/// What the parameters hold, going by every call of the program.
fn guess(
    world: &World<'_>,
    config: &Aot2Config,
    compiled: &CompiledSet,
    drafts: &[(Place, Lowered)],
    round: usize,
) -> Guesses {
    let mut calls: Vec<Sent> = Vec::new();
    let mut look = |function: FunctionRef, sent: &[Sent]| {
        let seen = sent.iter().map(|call| call.pc).collect();
        calls.extend_from_slice(sent);
        calls.extend(guesses::unseen(world, function, &seen));
    };
    let lowered: BTreeMap<FunctionRef, &Lowered> = drafts
        .iter()
        .map(|((function, _), lowered)| (*function, lowered))
        .collect();
    let copied: BTreeSet<FunctionRef> = lowered.keys().map(|&it| world.source(it)).collect();
    let copies = lowered.keys().copied().filter(|&it| world.source(it) != it);
    let mains = (0..world.program.units.len() as u32).map(|unit| FunctionRef {
        unit: UnitRef(unit),
        function: 0,
    });
    for function in all_functions(world.program)
        .into_iter()
        .chain(copies)
        .chain(mains)
    {
        match lowered.get(&function) {
            Some(body) => look(function, &body.sent),
            // Its copies speak for it.
            None if copied.contains(&function) => {}
            None => look(function, &Body::calls_of(world, config, compiled, function)),
        }
    }
    world.guesses.next(world, round, &calls)
}

/// A function's body, or the one that starts at the loop at an instruction.
type Place = (FunctionRef, Option<u32>);

fn lower_place(
    world: &World<'_>,
    config: &Aot2Config,
    compiled: &CompiledSet,
    (function, start): Place,
) -> Result<Lowered, SkipReason> {
    match start {
        Some(pc) => Body::lower_loop(world, config, compiled, function, pc),
        None => Body::lower(world, config, compiled, function, Mode::Body),
    }
}

/// The outermost loops of the program, but not those Tier 2 has a kernel for:
/// it runs them on raw numbers from the first round. With a profile, only
/// those of functions it saw in long loops.
fn loop_places(world: &World<'_>, config: &Aot2Config, functions: &[FunctionRef]) -> Vec<Place> {
    let is_long = |function: FunctionRef| {
        let source = world.source(function);
        let ran = |counts: &BTreeMap<_, u64>| counts.get(&source).copied().unwrap_or(0);
        config.calls.is_empty()
            || config.everything
            || ran(&config.steps) / LONG >= ran(&config.calls).max(1)
    };
    let mains = world.owns_its_globals().then(|| {
        (0..world.program.units.len() as u32).map(|unit| FunctionRef {
            unit: UnitRef(unit),
            function: 0,
        })
    });
    mains
        .into_iter()
        .flatten()
        .chain(functions.iter().copied())
        .filter(|&function| config.everything || !config.kernels.contains(&world.source(function)))
        .filter(|&function| is_long(function))
        .filter_map(|function| Some((function, world.function(function)?.1)))
        .flat_map(|(function, f)| {
            let starts = lower::loops(f).into_iter();
            starts.map(move |(pc, _)| (function, Some(pc)))
        })
        .collect()
}

/// The instructions of one call from which on it is worth to go on in compiled
/// code after leaving it.
const LONG: u64 = 1000;
/// What the interpreter needs for a call and its return, in instructions.
const CALL_STEPS: i64 = 8;

/// What the candidates gain in each other's company.
///
/// [`worth`] has to guess what a program does. A profile says which functions
/// it spends its requests in, and those gain most from each other: a function
/// left out turns every call from a body into one that leaves it. So with a
/// profile, every function that ran is wanted, and only the ones Tier 2 has a
/// kernel for must still prove that they beat it.
struct Gains<'a> {
    drafts: &'a [(Place, Lowered)],
    /// In the profile, if there is one. One for every candidate.
    calls: Option<BTreeMap<FunctionRef, i64>>,
    /// By draft: the instructions it ran in the profile.
    steps: Vec<i64>,
    /// By draft: whether it is judged by [`worth`].
    judged: Vec<bool>,
}

impl<'a> Gains<'a> {
    fn new(world: &World<'_>, config: &Aot2Config, drafts: &'a [(Place, Lowered)]) -> Self {
        let profiled = !config.calls.is_empty();
        // A profile knows a trait's method, not the class that ran it.
        let mut shares: BTreeMap<FunctionRef, u64> = BTreeMap::new();
        let functions: BTreeSet<_> = drafts.iter().map(|&((function, _), _)| function).collect();
        for &function in &functions {
            *shares.entry(world.source(function)).or_default() += 1;
        }
        let share = |counts: &BTreeMap<_, u64>, function| {
            let source = world.source(function);
            let count = counts.get(&source).copied().unwrap_or(0);
            let known = (function != source)
                .then(|| &world.copies()[function.function as usize])
                .and_then(|copy| runs_in_class(world, config, copy));
            let count = match known {
                Some(calls) => {
                    let all = config.calls.get(&source).copied().unwrap_or(1).max(1);
                    (u128::from(count) * u128::from(calls) / u128::from(all)) as u64
                }
                // Rounded up: one of the classes did run it.
                None => count.div_ceil(shares[&source]),
            };
            i64::try_from(count).unwrap_or(i64::MAX)
        };
        let calls = functions.iter().map(|&function| {
            let calls = share(&config.calls, function);
            (function, calls)
        });
        let steps = drafts
            .iter()
            .map(|((function, start), lowered)| {
                let calls = match profiled {
                    true => share(&config.calls, *function),
                    false => 1,
                };
                match (share(&config.steps, *function), start) {
                    (0, _) => calls.saturating_mul(lowered.words as i64),
                    // There is a body too, and it can leave.
                    (steps, Some(_)) if function.function != 0 => steps / 4,
                    (steps, _) => steps.saturating_add(calls.saturating_mul(CALL_STEPS)),
                }
            })
            .collect();
        let judged = |&((function, _), _): &(Place, Lowered)| {
            let kernel = || config.kernels.contains(&world.source(function));
            !config.everything && (!profiled || kernel())
        };
        Self {
            drafts,
            calls: profiled.then(|| calls.collect()),
            steps,
            judged: drafts.iter().map(judged).collect(),
        }
    }

    /// The ones worth having when only `members` are compiled.
    fn of(&self, members: &[usize]) -> impl Iterator<Item = (usize, u64)> {
        let calls = |function: FunctionRef| self.calls.as_ref().map_or(1, |calls| calls[&function]);
        let mut found = Vec::new();
        if members.iter().any(|&index| self.judged[index]) {
            let list: Vec<_> = members
                .iter()
                .map(|&index| (self.drafts[index].0, &self.drafts[index].1.worth))
                .collect();
            let profile = self.calls.as_ref().map(|_| &calls as &dyn Fn(_) -> _);
            found = worth::worthwhile(&list, profile);
            for (index, _) in &mut found {
                *index = members[*index];
            }
            found.retain(|&(index, _)| self.judged[index]);
        }
        let wanted = members.iter().filter(|&&index| !self.judged[index]);
        found.extend(wanted.map(|&index| (index, self.steps[index])));
        found
            .into_iter()
            .map(|(index, gain)| (index, gain.unsigned_abs()))
    }
}

/// The chosen functions as they are written into the module.
struct Code {
    /// The inline forms the bodies contain.
    leaves: Vec<Lowered>,
    bodies: BTreeMap<FunctionRef, Lowered>,
    loops: BTreeMap<(FunctionRef, u32), Lowered>,
    observers: BTreeSet<FunctionRef>,
}

impl Code {
    fn lower(
        world: &World<'_>,
        config: &Aot2Config,
        leaves: &BTreeSet<FunctionRef>,
        chosen: impl Iterator<Item = Place> + Clone,
    ) -> Self {
        let starts = chosen
            .clone()
            .filter_map(|(function, start)| Some((function, start?)));
        let chosen = chosen.filter_map(|(function, start)| start.is_none().then_some(function));
        // Who calls whom is settled now, and with it who needs a frame.
        let quiet = compiled_set(leaves, chosen.clone(), &BTreeSet::new());
        let observers = observers(&lower_all(world, config, &quiet, chosen.clone()));
        let compiled = compiled_set(leaves, chosen.clone(), &observers);
        let bodies = lower_all(world, config, &compiled, chosen);
        let loops: BTreeMap<_, _> = starts
            .filter_map(|(function, pc)| {
                let lowered = Body::lower_loop(world, config, &compiled, function, pc).ok()?;
                Some(((function, pc), lowered))
            })
            .collect();
        let inlined: BTreeSet<FunctionRef> = bodies
            .values()
            .chain(loops.values())
            .flat_map(|body| body.leaves.iter().copied())
            .collect();
        let leaves = inlined
            .into_iter()
            .filter_map(|leaf| Body::lower(world, config, &compiled, leaf, Mode::Leaf).ok())
            .collect();
        Self {
            leaves,
            bodies,
            loops,
            observers,
        }
    }

    fn sources(&self) -> impl Iterator<Item = &str> {
        let code = self.leaves.iter().chain(self.bodies.values());
        let code = code.chain(self.loops.values());
        code.map(|lowered| lowered.source.as_str())
    }

    /// The functions there is code of.
    fn functions(&self) -> BTreeSet<FunctionRef> {
        let code = self.bodies.values().chain(self.loops.values());
        let leaves = code.flat_map(|body| &body.leaves).copied();
        let loops = self.loops.keys().map(|&(function, _)| function);
        let bodies = self.bodies.keys().copied();
        bodies.chain(loops).chain(leaves).collect()
    }

    /// The files that lend it constants.
    fn quoted(&self) -> BTreeSet<UnitRef> {
        let code = self.leaves.iter().chain(self.bodies.values());
        let code = code.chain(self.loops.values());
        code.flat_map(|body| &body.quoted).copied().collect()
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

/// A trait method is worth a body per class while few classes use it, or in
/// the classes the profile saw it run in.
const CLASSES_PER_TRAIT: usize = 4;

/// How often the copy of a trait's method ran, if the profile says so.
fn runs_in_class(world: &World<'_>, config: &Aot2Config, copy: &TraitCopy) -> Option<u64> {
    let classes = config.in_classes.get(&copy.source)?;
    let calls = classes.get(&world.class(copy.class).name.to_ascii_lowercase());
    Some(calls.copied().unwrap_or(0))
}

fn shared_copies(world: &World<'_>, config: &Aot2Config) -> Vec<FunctionRef> {
    let mut users: BTreeMap<FunctionRef, usize> = BTreeMap::new();
    for copy in world.copies() {
        *users.entry(copy.source).or_default() += 1;
    }
    let unit = UnitRef(world.program.units.len() as u32);
    (0..)
        .zip(world.copies())
        .filter(|(_, copy)| match runs_in_class(world, config, copy) {
            Some(calls) => calls > 0,
            None => users[&copy.source] <= CLASSES_PER_TRAIT,
        })
        .map(|(function, _)| FunctionRef { unit, function })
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
