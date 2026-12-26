//! What a build knows about the program behind its AOT 2.0 bodies, and how
//! that is found again in a running VM.
//!
//! Generated code names everything by dense program-wide numbers. A file's
//! numbers start where the previous file's end, so one row per file turns a
//! number into a file and an index in it. Files are recognized by the hash of
//! their source: a changed file has no bodies.

use foldhash::{HashMap, HashMapExt};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use phera_extension_api::Registry;

use super::abi::{Aot2Exit, Aot2Runtime, Aot2Val};
use super::natives::Frameless;
use crate::Vm;

/// A compiled function: `$this` (or a called class) and the arguments.
pub type Aot2Entry<R> = fn(&mut R, u32, &[Aot2Val]) -> Aot2Exit;

/// The first program-wide number of each kind in one file.
#[derive(Clone, Copy, Debug)]
pub struct UnitRow {
    pub hash: [u8; 16],
    pub constants: u32,
    pub names: u32,
    pub symbols: u32,
    pub types: u32,
    pub functions: u32,
    /// The first of its [`fallback_sites`].
    pub sites: u32,
}

/// A class of the program: its lowercase name and where it is declared.
#[derive(Clone, Copy, Debug)]
pub struct ClassRow {
    pub name: &'static str,
    /// The declaring file, and the class's number in it; `u32::MAX` for a
    /// class the numbering has but no body relies on.
    pub unit: u32,
    pub class: u32,
    /// [`layout_hash`] of its instance property slots; zero for a class
    /// whose slots the build does not know.
    pub layout: u64,
}

/// A body for a trait method in one class that uses the trait, where the VM
/// makes a function of its own of it.
#[derive(Clone, Copy, Debug)]
pub struct CopyRow {
    pub class: u32,
    /// The number of the method in the trait.
    pub source: u32,
    /// Its own number, past those of the files.
    pub function: u32,
    /// The first of its own [`fallback_sites`], past those of the files.
    pub sites: u32,
}

/// The names of a class's instance property slots, in order, as one number
/// that is never zero.
pub fn layout_hash<'a>(names: impl Iterator<Item = &'a [u8]>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |byte: u8| hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    for name in names {
        name.iter().copied().for_each(&mut add);
        add(0xff);
    }
    hash | 1
}

/// The instructions of a file that call `strlen()` in a namespace: the place
/// of the function, `{main}` being 0, and the instruction. PHP binds such a
/// call where it runs first: to the namespace's function if that exists then,
/// and else to the global one for good.
pub fn fallback_sites(
    unit: &phera_bytecode::CompiledUnit,
) -> impl Iterator<Item = (u32, u32)> + '_ {
    use phera_bytecode::Instruction;
    let functions = (0..).zip(std::iter::once(&unit.main).chain(&unit.functions));
    functions.flat_map(move |(index, function)| {
        let has_fallback = |op: &Instruction| match *op {
            Instruction::InitCall { function } | Instruction::GuardBuiltin { function, .. } => {
                let symbol = unit.symbols.get(function.index());
                symbol.is_some_and(|symbol| symbol.fallback.is_some())
            }
            _ => false,
        };
        let code = (0..).zip(&function.instructions);
        code.filter(move |&(_, op)| has_fallback(op))
            .map(move |(pc, _)| (index, pc))
    })
}

/// A register that a body starting at a loop takes over from the frame.
#[derive(Clone, Copy, Debug)]
pub struct Wanted {
    /// Past the registers: a running `foreach`. With
    /// [`CELL`](super::abi::CELL): the reference this register is, or nothing
    /// if it has a value of its own.
    pub slot: u16,
    /// The kinds of value it may hold, as in
    /// [`SoundMask`](phera_bytecode::facts::SoundMask).
    pub mask: u16,
    /// An object is of exactly this class, by its number, or (`false`) of it
    /// or one below it.
    pub class: Option<(bool, u32)>,
}

/// A body that starts at a loop of a function, or of `{main}`.
#[derive(Clone, Copy)]
pub struct LoopRow {
    pub function: u32,
    /// The instruction the loop goes back to.
    pub pc: u32,
    /// What it takes, in the order it takes them.
    pub wants: &'static [Wanted],
    pub entry: Aot2Entry<Vm>,
}

/// A compiled function as the runtime calls it.
#[derive(Clone, Copy)]
pub(crate) struct CompiledBody {
    pub enter: Aot2Entry<Vm>,
    /// [`ProgramTables::wants`].
    pub wants: &'static [Wanted],
    /// [`ProgramTables::closures`].
    pub closure: Option<&'static ClosureRow>,
    /// It is one of [`ProgramTables::collectors`].
    pub collects: bool,
}

/// The function of a closure expression, whose body finds the captured
/// values behind its parameters.
#[derive(Clone, Copy, Debug)]
pub struct ClosureRow {
    pub function: u32,
    /// The class around the expression, by dense number.
    pub scope: Option<u32>,
    /// It has no `$this`: `static function`, or written in a static method.
    pub is_static: bool,
    /// A bit for each value it is called with that is a reference.
    pub references: u64,
}

/// The generated tables.
#[derive(Clone, Copy)]
pub struct ProgramTables {
    pub units: &'static [UnitRow],
    /// One row past the last file: how many of each kind there are.
    pub totals: UnitRow,
    /// The number past the last site, those of the copies included.
    pub sites: u32,
    /// By dense class number, ascending by name.
    pub classes: &'static [ClassRow],
    /// Ascending by class, then by source.
    pub copies: &'static [CopyRow],
    /// Lowercase names of the program's global functions, ascending, with
    /// the file that declares each.
    pub functions: &'static [(&'static str, u32)],
    /// Lowercase namespaced names the program calls and nothing declares, so
    /// that they mean the global function. Ascending.
    pub fallbacks: &'static [&'static str],
    /// The frameless natives, by number.
    pub natives: &'static [&'static str],
    /// Every compiled function with its name, ascending by number.
    pub entries: &'static [(u32, &'static str, Aot2Entry<Vm>)],
    /// The compiled functions whose callers announce themselves on the
    /// shadow stack before a direct call, ascending.
    pub observers: &'static [u32],
    /// Ascending by function, then by instruction.
    pub loops: &'static [LoopRow],
    /// What bodies take their parameters to be although nothing declares it.
    /// The build saw every compiled caller pass that; everyone else has to
    /// look first. Ascending by function.
    pub wants: &'static [(u32, &'static [Wanted])],
    /// Variadic functions that never write to the variable with the collected
    /// arguments, so that a trace can read it there. Ascending.
    pub collectors: &'static [u32],
    /// The compiled functions of closures, ascending.
    pub closures: &'static [ClosureRow],
}

/// How often a function was entered, and left before its end.
#[derive(Default)]
struct Tally {
    entered: AtomicU32,
    left: AtomicU32,
    /// Calls of an observing body, direct ones included: its prologue
    /// counts them.
    called: AtomicU32,
}

/// In place of the flags of a frame that was handed over, in the statistics:
/// a call from there got real frames, for a callee in the interpreter.
pub(super) const FRAMED: u32 = u32::MAX;

/// A body that leaves this often is measured against how often it ran.
const LEAVES_BEFORE_JUDGEMENT: u32 = 64;

/// See [`Aot2Program::count_entry`].
const STRIDE: u32 = 31;

/// By function number, instruction and flags of the frame: how many, and what
/// was there.
type Leaves = HashMap<(u32, u32, u32), (u64, String)>;

/// The tables of one process, indexed for the VM.
pub struct Aot2Program {
    tables: ProgramTables,
    by_hash: HashMap<[u8; 16], u32>,
    classes_by_name: HashMap<&'static str, u32>,
    functions_by_name: HashMap<&'static str, u32>,
    /// The class declared as number `class` of file `unit`.
    class_by_place: HashMap<(u32, u32), u32>,
    /// The file of every number, by kind.
    constant_units: Box<[u16]>,
    name_units: Box<[u16]>,
    symbol_units: Box<[u16]>,
    type_units: Box<[u16]>,
    function_units: Box<[u16]>,
    site_units: Box<[u16]>,
    entries: Box<[Option<CompiledBody>]>,
    /// By function number, one bit each: [`ProgramTables::observers`].
    observers: Box<[u64]>,
    /// By function number, one bit each: observing bodies that leave on
    /// nearly every call. Set once, by [`Aot2Program::count_leave`], and read
    /// by their prologues ([`Aot2Program::switched_off`]): direct calls of
    /// them go through the interpreter, as the runtime's calls do.
    off: Box<[AtomicU64]>,
    tallies: Box<[Tally]>,
    /// The VMs that entered a body so far.
    vms: AtomicU32,
    /// How often a loop went on in a body of its own.
    loops: AtomicU32,
    /// Where bodies left. Only filled when somebody asked ([`Aot2Program::record_leaves`]).
    leaves: OnceLock<Mutex<Leaves>>,
    /// The declaration that turned everything off, noted with them.
    stopped: OnceLock<String>,
    /// [`ProgramTables::natives`] as linked for the first request, and the
    /// built-in functions that was done with.
    natives: OnceLock<(Arc<Registry>, Arc<[Frameless]>)>,
}

/// Which of the numberings a number belongs to.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Constant,
    Name,
    Symbol,
    Type,
    Function,
    /// One of [`fallback_sites`].
    Site,
}

impl Aot2Program {
    pub fn new(tables: ProgramTables) -> Self {
        let units = tables.units;
        let spread = |first: fn(&UnitRow) -> u32| -> Box<[u16]> {
            let ends = units.iter().skip(1).chain([&tables.totals]).map(first);
            units
                .iter()
                .zip(ends)
                .enumerate()
                .flat_map(|(unit, (row, end))| {
                    std::iter::repeat_n(unit as u16, (end - first(row)) as usize)
                })
                .collect()
        };
        let copies = tables.copies.iter().map(|copy| copy.function + 1);
        let functions = copies.fold(tables.totals.functions, u32::max) as usize;
        let mut entries = vec![None; functions];
        for &(function, _, enter) in tables.entries {
            let wants = tables.wants.binary_search_by_key(&function, |row| row.0);
            let closures = tables.closures;
            let closure = closures.binary_search_by_key(&function, |row| row.function);
            if let Some(slot) = entries.get_mut(function as usize) {
                *slot = Some(CompiledBody {
                    enter,
                    wants: wants.map_or(&[], |index| tables.wants[index].1),
                    closure: closure.ok().map(|index| &closures[index]),
                    collects: tables.collectors.binary_search(&function).is_ok(),
                });
            }
        }
        let mut by_hash = HashMap::with_capacity(units.len());
        by_hash.extend(
            units
                .iter()
                .enumerate()
                .map(|(i, row)| (row.hash, i as u32)),
        );
        let mut observers = vec![0u64; functions.div_ceil(64)];
        for &function in tables.observers {
            if let Some(word) = observers.get_mut(function as usize / 64) {
                *word |= 1 << (function % 64);
            }
        }
        let numbered = || tables.classes.iter().enumerate();
        Self {
            by_hash,
            classes_by_name: numbered()
                .filter(|(_, row)| row.unit != u32::MAX)
                .map(|(i, row)| (row.name, i as u32))
                .collect(),
            functions_by_name: tables.functions.iter().copied().collect(),
            class_by_place: numbered()
                .filter(|(_, row)| row.unit != u32::MAX)
                .map(|(i, row)| ((row.unit, row.class), i as u32))
                .collect(),
            constant_units: spread(|row| row.constants),
            name_units: spread(|row| row.names),
            symbol_units: spread(|row| row.symbols),
            type_units: spread(|row| row.types),
            function_units: spread(|row| row.functions),
            site_units: spread(|row| row.sites),
            entries: entries.into(),
            observers: observers.into(),
            off: (0..functions.div_ceil(64))
                .map(|_| AtomicU64::new(0))
                .collect(),
            tallies: (0..functions).map(|_| Tally::default()).collect(),
            vms: AtomicU32::new(0),
            loops: AtomicU32::new(0),
            leaves: OnceLock::new(),
            stopped: OnceLock::new(),
            natives: OnceLock::new(),
            tables,
        }
    }

    /// The frameless natives of the program, linked with `link`. Requests of
    /// one server have the same built-in functions, so only the first one
    /// looks them up.
    pub(super) fn natives(
        &self,
        registry: &Arc<Registry>,
        link: impl Fn(&[&str]) -> Arc<[Frameless]>,
    ) -> Arc<[Frameless]> {
        let names = self.tables.natives;
        let (known, natives) = self.natives.get_or_init(|| (registry.clone(), link(names)));
        if Arc::ptr_eq(known, registry) {
            natives.clone()
        } else {
            link(names)
        }
    }

    /// How many numbers there are past those of the files.
    pub(super) fn copies(&self) -> usize {
        self.entries.len() - self.tables.totals.functions as usize
    }

    pub(super) fn sites(&self) -> u32 {
        self.tables.sites
    }

    pub fn bodies(&self) -> usize {
        self.tables.entries.len()
    }

    /// The bodies that start at a loop of this function.
    pub(super) fn loops_of(&self, function: u32) -> &'static [LoopRow] {
        let loops = self.tables.loops;
        let first = loops.partition_point(|row| row.function < function);
        let count = loops[first..].partition_point(|row| row.function == function);
        &loops[first..first + count]
    }

    /// How often a loop went on in a body of its own.
    pub fn loops_entered(&self) -> u32 {
        self.loops.load(Ordering::Relaxed)
    }

    pub(super) fn count_loop(&self) {
        self.loops.fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn tables(&self) -> &ProgramTables {
        &self.tables
    }

    pub(crate) fn unit(&self, hash: &[u8; 16]) -> Option<u32> {
        self.by_hash.get(hash).copied()
    }

    pub(super) fn class_named(&self, lowercase: &str) -> Option<u32> {
        self.classes_by_name.get(lowercase).copied()
    }

    /// The program's file that declares the global function of this name.
    pub(super) fn function_home(&self, lowercase: &str) -> Option<u32> {
        self.functions_by_name.get(lowercase).copied()
    }

    /// Whether the program relies on nothing declaring this function.
    pub(super) fn is_fallback(&self, lowercase: &str) -> bool {
        self.tables.fallbacks.binary_search(&lowercase).is_ok()
    }

    pub(super) fn class_at(&self, unit: u32, class: u32) -> Option<u32> {
        self.class_by_place.get(&(unit, class)).copied()
    }

    /// The file a number belongs to, and its index there.
    #[inline(always)]
    pub(super) fn place(&self, kind: Kind, number: u32) -> Option<(u32, u32)> {
        let units = match kind {
            Kind::Constant => &self.constant_units,
            Kind::Name => &self.name_units,
            Kind::Symbol => &self.symbol_units,
            Kind::Type => &self.type_units,
            Kind::Function => &self.function_units,
            Kind::Site => &self.site_units,
        };
        let unit = *units.get(number as usize)?;
        let row = &self.tables.units[usize::from(unit)];
        let first = match kind {
            Kind::Constant => row.constants,
            Kind::Name => row.names,
            Kind::Symbol => row.symbols,
            Kind::Type => row.types,
            Kind::Function => row.functions,
            Kind::Site => row.sites,
        };
        Some((u32::from(unit), number - first))
    }

    /// The trait methods with a body for this class, ascending by source.
    pub(super) fn copies_in(&self, class: u32) -> &'static [CopyRow] {
        let copies = self.tables.copies;
        let first = copies.partition_point(|copy| copy.class < class);
        let count = copies[first..].partition_point(|copy| copy.class == class);
        &copies[first..first + count]
    }

    /// The place of a copy's number among the copies.
    #[inline(always)]
    pub(super) fn copy_at(&self, number: u32) -> Option<usize> {
        Some(number.checked_sub(self.tables.totals.functions)? as usize)
    }

    pub(crate) fn first_function(&self, unit: u32) -> u32 {
        self.tables.units[unit as usize].functions
    }

    /// The body of function `number`, unless it left too often to be worth
    /// entering.
    #[inline]
    pub(crate) fn entry(&self, number: u32) -> Option<CompiledBody> {
        *self.entries.get(number as usize)?
    }

    /// Whether every direct caller of body `number` waits on the shadow
    /// stack while it runs.
    #[inline]
    pub(crate) fn observes(&self, number: u32) -> bool {
        let word = self.observers.get(number as usize / 64).copied();
        word.is_some_and(|word| word >> (number % 64) & 1 != 0)
    }

    /// Counts an entry of a body. The counters are shared between threads, so
    /// each VM writes only every [`STRIDE`]th of its entries down, and starts
    /// at a different one than the VM before it. `until` is its countdown.
    #[inline]
    pub(super) fn count_entry(&self, number: u32, until: &mut u32) {
        self.count(number, until, |tally| &tally.entered);
    }

    /// Counts a call of an observing body, by whoever made it. See
    /// [`Self::count_entry`]; `until` is a countdown of its own.
    #[inline]
    pub(crate) fn count_call(&self, number: u32, until: &mut u32) {
        self.count(number, until, |tally| &tally.called);
    }

    #[inline(always)]
    fn count(&self, number: u32, until: &mut u32, counter: impl Fn(&Tally) -> &AtomicU32) {
        match *until {
            0 => self.start_count(until),
            1 => {}
            _ => {
                *until -= 1;
                return;
            }
        }
        if *until == 1 {
            let is_exact = self.leaves.get().is_some();
            *until = if is_exact { 1 } else { STRIDE };
            let counter = counter(&self.tallies[number as usize]);
            counter.fetch_add(*until, Ordering::Relaxed);
        }
    }

    #[cold]
    fn start_count(&self, until: &mut u32) {
        *until = 1;
        if self.leaves.get().is_none() {
            *until += self.vms.fetch_add(1, Ordering::Relaxed) % STRIDE;
        }
    }

    /// Counts a body that handed its frame to the interpreter. `true` when
    /// the VM should stop entering it: rebuilding the frame costs more than
    /// the compiled part saved.
    #[cold]
    pub(super) fn count_leave(&self, number: u32) -> bool {
        let tally = &self.tallies[number as usize];
        let left = tally.left.load(Ordering::Relaxed).wrapping_add(1);
        tally.left.store(left, Ordering::Relaxed);
        // Running compiled up to a late leave still pays for most bodies:
        // their direct callers keep calling them, unless they leave nearly
        // every time. Each VM may not have written up to a stride of calls
        // down yet: that many more are assumed.
        let pending = STRIDE.saturating_mul(self.vms.load(Ordering::Relaxed));
        let called = tally.called.load(Ordering::Relaxed).saturating_add(pending);
        let always = left >= LEAVES_BEFORE_JUDGEMENT && left >= called - called / 8;
        if always
            && self.observes(number)
            && let Some(word) = self.off.get(number as usize / 64)
        {
            word.fetch_or(1 << (number % 64), Ordering::Relaxed);
        }
        self.is_off(number)
    }

    /// Whether body `number` was switched off in any VM. Unlike
    /// [`Self::is_off`], which follows the counters, it stays so.
    #[inline(always)]
    pub(crate) fn switched_off(&self, number: u32) -> bool {
        let word = self.off.get(number as usize / 64);
        word.is_some_and(|word| word.load(Ordering::Relaxed) >> (number % 64) & 1 != 0)
    }

    pub(crate) fn is_off(&self, number: u32) -> bool {
        let tally = &self.tallies[number as usize];
        let left = tally.left.load(Ordering::Relaxed);
        left >= LEAVES_BEFORE_JUDGEMENT && left >= tally.entered.load(Ordering::Relaxed) / 4
    }

    /// Remembers from now on where bodies leave.
    pub fn record_leaves(&self) {
        self.leaves.get_or_init(Mutex::default);
    }

    /// Whether [`Self::record_leaves`] asked for statistics.
    pub(super) fn records(&self) -> bool {
        self.leaves.get().is_some()
    }

    /// No body runs any more because of this declaration.
    pub(super) fn note_stop(&self, describe: impl FnOnce() -> String) {
        if self.records() {
            self.stopped.get_or_init(describe);
        }
    }

    /// A body handed over a frame of `function` at instruction `pc`.
    #[cold]
    pub(super) fn note_leave(
        &self,
        (function, pc, flags): (u32, u32, u32),
        describe: impl FnOnce() -> String,
    ) {
        if let Some(leaves) = self.leaves.get()
            && let Ok(mut leaves) = leaves.lock()
        {
            let leave = leaves
                .entry((function, pc, flags))
                .or_insert_with(|| (0, describe()));
            leave.0 += 1;
        }
    }

    /// The counters as lines of text, the busiest bodies and exits first.
    pub fn report(&self) -> String {
        use std::fmt::Write as _;
        let name = |number: u32| {
            let found = self
                .tables
                .entries
                .binary_search_by_key(&number, |&(number, ..)| number);
            found.map_or("?", |index| self.tables.entries[index].1)
        };
        let mut ran = self.statistics();
        ran.sort_by_key(|&(_, entered, _)| std::cmp::Reverse(entered));
        let sum = |pick: fn(&(u32, u32, u32)) -> u32| -> u64 {
            ran.iter().map(|row| u64::from(pick(row))).sum()
        };
        let mut text = format!(
            "aot2: {} bodies, {} ran; entered {} times, left early {} times\n",
            self.bodies(),
            ran.len(),
            sum(|row| row.1),
            sum(|row| row.2)
        );
        let _ = writeln!(
            text,
            "aot2: {} loops; entered {} times",
            self.tables.loops.len(),
            self.loops_entered()
        );
        if let Some(name) = self.stopped.get() {
            let _ = writeln!(text, "aot2: stopped by {name}");
        }
        for &(number, entered, left) in &ran {
            let off = if self.is_off(number) { " off" } else { "" };
            let _ = writeln!(text, "aot2: {entered:>10} {left:>8}{off} {}", name(number));
        }
        let leaves = self.leaves.get().and_then(|leaves| leaves.lock().ok());
        let mut leaves: Vec<_> = leaves
            .iter()
            .flat_map(|leaves| leaves.iter().map(|(&at, (count, what))| (*count, at, what)))
            .collect();
        leaves.sort_unstable_by(|a, b| b.cmp(a));
        for (count, (function, pc, flags), what) in leaves.into_iter().take(1000) {
            let name = name(function);
            if flags == FRAMED {
                let _ = writeln!(text, "aot2: framed {count:>8} {name} at {pc} {what}");
                continue;
            }
            let _ = writeln!(
                text,
                "aot2: left {count:>8} {name} at {pc} flags {flags} {what}"
            );
        }
        text
    }

    /// Function number, entries and leaves of every body that ran.
    pub fn statistics(&self) -> Vec<(u32, u32, u32)> {
        (0..)
            .zip(&self.tallies)
            .map(|(number, tally)| {
                let read = |count: &AtomicU32| count.load(Ordering::Relaxed);
                let entered = read(&tally.entered);
                // Only its prologue saw the calls of a body called directly.
                let ran = entered != 0 || read(&tally.called) != 0;
                (number, entered, read(&tally.left), ran)
            })
            .filter(|&(.., ran)| ran)
            .map(|(number, entered, left, _)| (number, entered, left))
            .collect()
    }
}

/// `registry` needs the runtime to be the VM.
const _: fn() = || {
    fn hosts<R: Aot2Runtime>() {}
    hosts::<Vm>();
};
