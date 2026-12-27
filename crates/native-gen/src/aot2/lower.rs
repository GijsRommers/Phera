//! One PHP function as compact safe Rust.
//!
//! ```php
//! function sum(int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) $s += $i; return $s; }
//! ```
//!
//! becomes a loop over `i64` locals. Every register has an abstract value
//! ([`Slot`]): a set of PHP types, and whether it owns a counted reference.
//! A register proven to hold an integer, a bool or a float is a bare machine
//! value; anything else is one `Aot2Val`.
//!
//! ## One walk, two uses
//!
//! Analysis and emission are the same code. [`Body::step`] emits Rust for an
//! instruction and updates the abstract state; the analysis runs it until the
//! states at block entries stop changing and throws the text away. So what a
//! state claims and what the text does cannot drift apart.
//!
//! ## Leaving
//!
//! Integer overflow, an unassigned variable, a missing array key: the body
//! does not handle these. It breaks to the end of the function with the
//! number of an exit site, and the interpreter repeats that instruction from
//! the same registers. That is also what makes `int + int` an integer here:
//! the one case where PHP answers with a float has left.
//!
//! Which registers own a counted value is known at every instruction, so the
//! `rc_mask` of an exit is a constant in its site, not something the body
//! keeps up to date.

mod bridge;
mod calls;
mod cells;
mod constants;
mod ops;
mod paths;
mod statics;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use phera_bytecode::facts::{
    ClassBound, ClassRef, FunctionFlags, FunctionRef, SoundMask, SoundType, UnitRef,
};
use phera_bytecode::{CompiledUnit, Function, Instruction as I, SymbolId, TypeMask};

use super::flow::{Arg, Flow, Kind, landing_of};
use phera_vm::aot2::fallback_sites;

use super::guesses::Sent;
use super::resolve::{Namespaced, World};
use super::worth::{DECLINED, ONCE, Worth, runs};
use super::{Aot2Config, abi};

/// A longer argument list gains nothing from a register calling convention.
const MAX_PARAMETERS: usize = 12;

/// The longest body, in instructions, that is copied into its callers.
const MAX_LEAF: usize = 12;

/// Why a function has no AOT 2.0 body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkipReason {
    Generator,
    ReturnsReference,
    ReferenceParameter,
    /// `$$name`, `extract`, `include`: variables reachable by name.
    DynamicScope,
    /// `func_get_args` and its relatives.
    /// A closure with `use` variables.
    Captures,
    TooManyParameters,
    /// A call with more than [`abi::MAX_ARGUMENTS`] that the interpreter
    /// cannot make as a whole.
    TooManyArguments,
    /// More than [`abi::MAX_SLOTS`] registers are in use at exits.
    TooManySlots(u32),
    /// A `goto` into a loop.
    Irreducible,
    /// The generator wrote a jump to a block whose label is not around the
    /// jump. It is a bug of the generator; the interpreter runs the function
    /// rather than the build failing on it.
    LabelOutOfScope,
    /// The first block always leaves for the interpreter at this instruction.
    Unsupported(u32),
    /// It calls `strlen()` in a namespace where the program also has
    /// `App\strlen`: which one is meant is settled when the call first runs.
    Shadowed,
    /// `self` and `$this` differ per class that uses the trait.
    TraitMethod,
    Malformed,
}

/// What the generator knows about a function that has a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Compiled {
    /// Has a body that can be called.
    pub body: bool,
    /// Also available as a pure function inlined at the call.
    pub leaf: bool,
    /// Can throw, run unknown code or recurse, so its callers announce
    /// themselves on the shadow stack.
    pub observes: bool,
}

pub(super) type CompiledSet = BTreeMap<FunctionRef, Compiled>;

/// The abstract value of one register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Slot {
    mask: SoundMask,
    class: ClassBound,
    /// May be a counted value. Cleared for a string constant, for instance.
    counted: bool,
    /// The reference, if counted, belongs to this register.
    owned: bool,
    /// The string constant this register stands for, or [`LOADED`]. Its
    /// local does not have the value then: whoever needs it as a value loads
    /// it first ([`Body::load_text`]), and an exit names the constant.
    literal: u32,
    /// The string, if it is one, is a single byte in the word itself, such
    /// as `$text[$i]`: nothing counts it, and equal ones are equal words.
    byte: bool,
}

/// Not only known as a constant: the register's local has the value.
const LOADED: u32 = u32::MAX;

/// How a register's value is represented in the generated code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rep {
    Empty,
    Int,
    Bool,
    Float,
    Boxed,
}

const COUNTED: SoundMask = SoundMask(
    SoundMask::STRING.0
        | SoundMask::ARRAY.0
        | SoundMask::OBJECT.0
        | SoundMask::RESOURCE.0
        | cells::SHARED.0
        // An integer outside 48 bits, once it is boxed.
        | SoundMask::INT.0,
);
/// Releasing one of these can reach a destructor.
const DESTRUCTIBLE: SoundMask =
    SoundMask(SoundMask::ARRAY.0 | SoundMask::OBJECT.0 | SoundMask::RESOURCE.0 | cells::SHARED.0);
/// Any value, but not an unassigned variable.
const VALUE: SoundMask = SoundMask(SoundMask::UNKNOWN.0 & !SoundMask::UNDEF.0);

impl Slot {
    const EMPTY: Self = Self {
        mask: SoundMask::NONE,
        class: ClassBound::Any,
        counted: false,
        owned: false,
        literal: LOADED,
        byte: false,
    };
    const BYTE: Self = Self {
        counted: false,
        owned: false,
        byte: true,
        ..Self::STRING
    };
    const INT: Self = Self::of(SoundMask::INT);
    const BOOL: Self = Self::of(SoundMask::BOOL);
    const FLOAT: Self = Self::of(SoundMask::FLOAT);
    const NULL: Self = Self::of(SoundMask::NULL);
    const UNDEF: Self = Self::of(SoundMask::UNDEF);
    const STRING: Self = Self::of(SoundMask::STRING);
    const ARRAY: Self = Self::of(SoundMask::ARRAY);
    const VALUE: Self = Self::of(VALUE);

    const fn of(mask: SoundMask) -> Self {
        Self::typed(SoundType {
            mask,
            class: ClassBound::Any,
        })
    }

    const fn typed(ty: SoundType) -> Self {
        let counted = ty.mask.intersects(COUNTED);
        Self {
            mask: ty.mask,
            class: ty.class,
            counted,
            owned: counted,
            literal: LOADED,
            byte: false,
        }
    }

    const fn ty(self) -> SoundType {
        SoundType {
            mask: self.mask,
            class: self.class,
        }
    }

    fn rep(self) -> Rep {
        match self.mask {
            SoundMask::NONE => Rep::Empty,
            SoundMask::INT => Rep::Int,
            SoundMask::FLOAT => Rep::Float,
            mask if SoundMask::BOOL.contains(mask) => Rep::Bool,
            _ => Rep::Boxed,
        }
    }

    /// Whether an exit must release this register.
    fn holds(self) -> bool {
        self.counted && self.owned && self.rep() == Rep::Boxed
    }

    fn can_destruct(self) -> bool {
        self.holds() && self.mask.intersects(DESTRUCTIBLE)
    }

    fn may_be(self, kind: SoundMask) -> bool {
        self.mask.intersects(kind)
    }

    /// Either of two values that meet at a block entry. One that nothing
    /// reads again is dropped, unless it owns something.
    fn join(self, other: Self, live: bool, world: &World<'_>) -> Self {
        let keep = |slot: Self| {
            if live || slot.holds() {
                slot
            } else {
                Self::EMPTY
            }
        };
        let (a, b) = (keep(self), keep(other));
        match (a.rep(), b.rep()) {
            (Rep::Empty, Rep::Empty) => Self::EMPTY,
            (Rep::Empty, _) | (_, Rep::Empty) => {
                let full = if a.rep() == Rep::Empty { b } else { a };
                if full.holds() {
                    Self {
                        mask: full.mask.union(SoundMask::UNDEF),
                        ..full
                    }
                } else {
                    Self::EMPTY
                }
            }
            _ => {
                let ty = world.either(a.ty(), b.ty());
                let mixed = Self::typed(ty).rep() == Rep::Boxed;
                let int = mixed && (a.rep() == Rep::Int || b.rep() == Rep::Int);
                Self {
                    mask: ty.mask,
                    class: ty.class,
                    counted: a.counted || b.counted || int,
                    owned: a.owned || b.owned || int,
                    literal: if a.literal == b.literal {
                        a.literal
                    } else {
                        LOADED
                    },
                    byte: a.byte && b.byte,
                }
            }
        }
    }
}

pub(super) type State = Vec<Slot>;

/// A value an instruction reads.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Operand {
    Reg(usize),
    Int(i32),
}

/// A site before the registers are numbered densely.
#[derive(Debug, Clone, PartialEq)]
struct SiteDraft {
    pc: u32,
    callee: u32,
    flags: u32,
    take: u32,
    state: State,
    taken: Vec<usize>,
    /// Index into [`Body::pending`].
    pending: usize,
}

/// Whether control goes on to the next step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Continue,
    Ends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    Body,
    /// Parameters are borrowed, there is no exit site, and the answer is an
    /// `Option`: `None` leaves the whole call to the caller's exit.
    Leaf,
}

/// The text and the facts of one lowered function.
#[derive(Debug, Clone)]
pub(super) struct Lowered {
    pub source: String,
    /// Bodies it calls directly.
    pub callees: BTreeSet<FunctionRef>,
    /// Functions it has inline.
    pub leaves: BTreeSet<FunctionRef>,
    /// Functions it has called by their number.
    pub named: BTreeSet<FunctionRef>,
    /// Files whose constants it loads, although it is from another one.
    pub quoted: BTreeSet<UnitRef>,
    /// It hands control to code the generator does not know.
    pub slow_calls: bool,
    pub words: usize,
    pub sites: usize,
    pub worth: Worth,
    /// For a body that starts at a loop: what it takes over from the frame.
    pub wants: Vec<(usize, SoundType)>,
    pub sent: Vec<Sent>,
}

pub(super) struct Body<'a> {
    world: &'a World<'a>,
    config: &'a Aot2Config,
    compiled: &'a CompiledSet,
    target: FunctionRef,
    /// The file its instructions are in.
    home: usize,
    unit: &'a CompiledUnit,
    f: &'a Function,
    flow: Flow,
    /// Static variables that are read again before each use.
    statics: Vec<statics::WrittenStatic>,
    scope: Option<ClassRef>,
    is_static: bool,
    mode: Mode,
    /// Where the body starts if not at the function's first instruction: at
    /// this one, which a loop goes back to. See [`Body::lower_loop`].
    start: Option<u32>,
    /// The last instruction of that loop. What comes after it is left to the
    /// interpreter: it runs once, and the next loop has a body of its own.
    last: u32,
    /// The block it starts with.
    root: usize,
    /// The temporaries nothing reads there, if it starts at a loop. The code
    /// may leave something in them for the next turn, but gets nothing.
    idle: BTreeSet<usize>,
    /// It is only looked at what registers are likely to hold, so steps
    /// without code do not end it.
    probing: bool,

    // Analysis.
    entry: Vec<Option<State>>,
    edges: BTreeSet<(usize, usize)>,
    /// The first instruction that throws into each handler.
    throwers: Vec<u32>,
    /// The representations each slot ever has, one bit per `Rep`.
    reps: Vec<u8>,
    changed: BTreeSet<usize>,
    emitting: bool,

    // Emission.
    graph: Graph,
    /// The labels around the code being written: [`Labels`].
    labels: Labels,
    out: String,
    depth: usize,
    temps: usize,
    /// The block and the step being lowered.
    current: usize,
    at: usize,
    sites: Vec<SiteDraft>,
    pending: Vec<String>,
    declines: bool,
    exits: bool,
    callees: BTreeSet<FunctionRef>,
    leaves: BTreeSet<FunctionRef>,
    named: BTreeSet<FunctionRef>,
    quoted: BTreeSet<UnitRef>,
    slow_calls: bool,
    worth: Worth,
    /// The functions the step being lowered may call directly.
    /// The bodies the current step calls, if it calls PHP functions by their
    /// code: none of them for one that is in line.
    targets: Option<Vec<FunctionRef>>,
    /// The block being lowered ends in the interpreter or in a `throw`.
    is_cold: bool,
    /// Where the blocks are that the step being lowered has inside it.
    nested: Vec<std::ops::Range<usize>>,
    failure: Option<SkipReason>,
    /// Inside an attempt ([`Body::attempt`]): its label, where a decline
    /// goes instead of to the interpreter.
    fallback: Option<usize>,
    /// The next step, when the step being lowered did its work too.
    absorbed: Option<usize>,
    /// The instruction that names the callee of the call being lowered.
    calling: u32,
    sent: Vec<Sent>,
}

/// Blocks in the nesting order generated code gives them: reverse postorder,
/// the dominator tree, and which blocks need a label.
#[derive(Debug, Clone, Default)]
struct Graph {
    /// Position in reverse postorder; `usize::MAX` for an unreachable block.
    order: Vec<usize>,
    /// Blocks placed after their dominator because several jumps reach them,
    /// in reverse postorder.
    merges: Vec<Vec<usize>>,
    is_merge: Vec<bool>,
    is_loop: Vec<bool>,
    /// In how many loops each block is.
    depth: Vec<u32>,
    /// How often each block is expected to run in one round of the loops it
    /// is in, of [`ONCE`]: the ways out of a block are as likely as another.
    share: Vec<i64>,
}

impl Graph {
    /// `handlers`: the first block that an exception arrives at.
    fn new(
        (blocks, handlers): (usize, usize),
        edges: &BTreeSet<(usize, usize)>,
        root: usize,
    ) -> Result<Self, SkipReason> {
        let mut successors = vec![Vec::new(); blocks];
        let mut predecessors = vec![Vec::new(); blocks];
        for &(from, to) in edges {
            successors[from].push(to);
            predecessors[to].push(from);
        }
        let mut postorder = Vec::with_capacity(blocks);
        let mut seen = vec![false; blocks];
        let mut stack = vec![(root, 0)];
        seen[root] = true;
        while let Some((block, next)) = stack.pop() {
            // Highest first, so that source order survives where it can.
            let count = successors[block].len();
            if next == count {
                postorder.push(block);
                continue;
            }
            stack.push((block, next + 1));
            let to = successors[block][count - 1 - next];
            if !seen[to] {
                seen[to] = true;
                stack.push((to, 0));
            }
        }
        let sequence: Vec<usize> = postorder.iter().rev().copied().collect();
        let mut order = vec![usize::MAX; blocks];
        for (position, &block) in sequence.iter().enumerate() {
            order[block] = position;
        }
        // Cooper, Harvey and Kennedy's iteration, on reverse postorder
        // positions.
        let mut dominator = vec![usize::MAX; blocks];
        dominator[root] = root;
        let meet = |dominator: &[usize], mut a: usize, mut b: usize| {
            while a != b {
                while order[a] > order[b] {
                    a = dominator[a];
                }
                while order[b] > order[a] {
                    b = dominator[b];
                }
            }
            a
        };
        loop {
            let mut changed = false;
            for &block in sequence.iter().skip(1) {
                let found = predecessors[block]
                    .iter()
                    .copied()
                    .filter(|&from| dominator[from] != usize::MAX)
                    .reduce(|a, b| meet(&dominator, a, b));
                let found = found.ok_or(SkipReason::Malformed)?;
                if dominator[block] != found {
                    dominator[block] = found;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let mut is_loop = vec![false; blocks];
        let mut is_merge = vec![false; blocks];
        let mut merges = vec![Vec::new(); blocks];
        for &block in &sequence {
            let mut forward = 0;
            for &from in &predecessors[block] {
                if order[from] >= order[block] {
                    if meet(&dominator, from, block) != block {
                        return Err(SkipReason::Irreducible);
                    }
                    is_loop[block] = true;
                } else {
                    forward += 1;
                }
            }
            if forward > 1 {
                is_merge[block] = true;
                merges[dominator[block]].push(block);
            }
        }
        // A loop is what reaches a jump back to its head without the head.
        let mut depth = vec![0; blocks];
        // Outer loops come first.
        let mut loops: Vec<(usize, Vec<bool>)> = Vec::new();
        for &head in sequence.iter().filter(|&&block| is_loop[block]) {
            let mut inside = vec![false; blocks];
            inside[head] = true;
            let back = predecessors[head].iter().copied();
            let mut open: Vec<usize> = back.filter(|&from| order[from] >= order[head]).collect();
            while let Some(block) = open.pop() {
                if !std::mem::replace(&mut inside[block], true) {
                    open.extend(&predecessors[block]);
                }
            }
            for (depth, _) in depth.iter_mut().zip(&inside).filter(|(_, inside)| **inside) {
                *depth += 1;
            }
            loops.push((head, inside));
        }
        let mut share = vec![0; blocks];
        share[root] = ONCE;
        for &block in &sequence {
            share[block] = share[block].clamp(1, ONCE);
            // Out of a loop goes what came into it, however it gets there.
            let around = |to: usize| {
                let left = |(_, inside): &&(usize, Vec<bool>)| inside[block] && !inside[to];
                loops.iter().find(left).map(|(head, _)| *head)
            };
            let (stay, leave): (Vec<usize>, Vec<usize>) = successors[block]
                .iter()
                .partition(|&&to| around(to).is_none());
            let stay: Vec<usize> = stay.into_iter().filter(|&to| to < handlers).collect();
            for &to in stay.iter().filter(|&&to| order[to] > order[block]) {
                share[to] += share[block] / stay.len() as i64;
            }
            for to in leave {
                share[to] += around(to).map_or(0, |head| share[head]);
            }
        }
        Ok(Self {
            order,
            merges,
            is_merge,
            is_loop,
            depth,
            share,
        })
    }
}

/// The labels around the code being written, a bit per block: of the blocks
/// that merges are placed behind (`'b{block}`) and of loop heads
/// (`'l{block}`). A block's code is not inside itself, so a label is never
/// open twice.
#[derive(Debug, Clone, Default)]
struct Labels {
    merges: Vec<u64>,
    loops: Vec<u64>,
}

impl Labels {
    fn set(words: &mut Vec<u64>, block: usize, open: bool) {
        let word = block / 64;
        if word >= words.len() {
            words.resize(word + 1, 0);
        }
        let bit = 1 << (block % 64);
        match open {
            true => words[word] |= bit,
            false => words[word] &= !bit,
        }
    }

    fn has(words: &[u64], block: usize) -> bool {
        words
            .get(block / 64)
            .is_some_and(|word| word >> (block % 64) & 1 != 0)
    }
}

/// The abstract value a parameter arrives with, the same for the caller and
/// the body. The frame checks or coerces arguments before either runs.
fn parameter(world: &World<'_>, target: FunctionRef, f: &Function, index: usize) -> Slot {
    if world
        .references(target, f)
        .checked_shr(index as u32)
        .unwrap_or(0)
        & 1
        != 0
    {
        let mut slot = cells::REFERENCE;
        if f.parameters.get(index).is_some_and(|it| it.has_default) {
            slot.mask = slot.mask.union(SoundMask::UNDEF);
        }
        return slot;
    }
    let mut ty = world.parameter_in(target, f, index);
    let Some(parameter) = f.parameters.get(index) else {
        // What a closure captured, or that there was nothing.
        if world.guesses.parameter(target, index).is_none() {
            ty.mask = ty.mask.union(SoundMask::UNDEF);
        }
        return Slot::typed(ty);
    };
    if parameter.variadic {
        return Slot::ARRAY;
    }
    if parameter.has_default {
        ty.mask = ty.mask.union(SoundMask::UNDEF);
    }
    Slot::typed(ty)
}

/// The parameters whose type is only a guess, which whoever is not a compiled
/// caller has to look at.
pub(super) fn guessed(world: &World<'_>, target: FunctionRef) -> Vec<(usize, SoundType)> {
    let Some((_, f)) = world.function(target) else {
        return Vec::new();
    };
    let guesses = world.guesses.of(target);
    guesses
        .map(|(index, _)| (index, parameter(world, target, f, index).ty()))
        .collect()
}

/// Whether compiled callers can collect the last arguments of a variadic
/// function in an array themselves. A trace shows what was passed, and a
/// frame made later finds that in the variable, unless the body writes to it.
pub(super) fn collects(world: &World<'_>, target: FunctionRef) -> bool {
    let Some((unit, f)) = world.function(target) else {
        return false;
    };
    let Some((last, index)) = f.parameters.last().zip(f.parameters.len().checked_sub(1)) else {
        return false;
    };
    let widens = last.ty.is_some_and(|ty| {
        let mask = unit
            .types
            .get(ty.index())
            .map_or(TypeMask::FLOAT, |ty| ty.mask);
        mask.intersects(TypeMask::FLOAT) && !mask.intersects(TypeMask::INT)
    });
    let home = world.source(target).unit.0 as usize;
    last.variadic
        && !last.by_reference
        && !widens
        && !f.observes_arguments
        && !f.dynamic_scope
        && !f.instructions.iter().any(|&op| {
            let mut written = false;
            let known = super::flow::operands(
                f,
                op,
                |_| {},
                |reg| written |= reg.index() == index && !bridge::only_reads(f, op, reg),
            );
            written || !known
        })
        && !cells::cells_of(world, (home, target, f)).contains(&index)
}

/// How many values a body is called with: the parameters, and behind them
/// what a closure captured.
pub(super) fn arity(f: &Function) -> usize {
    f.parameters.len() + usize::from(f.captures)
}

fn parameter_type(slot: Slot) -> &'static str {
    match slot.rep() {
        Rep::Int => "i64",
        Rep::Bool => "bool",
        Rep::Float => "f64",
        _ => "Aot2Val",
    }
}

pub(super) fn body_name(target: FunctionRef) -> String {
    format!("aot2_u{}_f{}", target.unit.0, target.function)
}

/// The body that starts at the loop at `pc`.
pub(super) fn loop_name(target: FunctionRef, pc: u32) -> String {
    format!("{}_l{pc}", body_name(target))
}

/// The outermost loops of a function: the instruction that others behind it
/// jump back to, and the last one that is part of the loop.
pub(super) fn loops(f: &Function) -> Vec<(u32, u32)> {
    let mut found: Vec<(u32, u32)> = (0..)
        .zip(&f.instructions)
        .filter_map(|(pc, &op)| Some((super::flow::target(Kind::Op(op))?.0, pc)))
        .filter(|&(start, end)| start <= end)
        .collect();
    found.sort_unstable();
    let mut loops: Vec<(u32, u32)> = Vec::new();
    for (start, end) in found {
        match loops.last_mut() {
            Some((_, last)) if start <= *last => *last = end.max(*last),
            _ => loops.push((start, end)),
        }
    }
    loops
}

/// Functions no body can stand for, whatever their instructions.
pub(super) fn eligible(unit: &CompiledUnit, f: &Function) -> Result<(), SkipReason> {
    if f.is_generator {
        Err(SkipReason::Generator)
    } else if f.returns_reference {
        Err(SkipReason::ReturnsReference)
    } else if f.dynamic_scope && reads_names(unit, f) {
        Err(SkipReason::DynamicScope)
    } else if f.parameters.iter().any(|it| it.by_reference && it.variadic) {
        Err(SkipReason::ReferenceParameter)
    } else if arity(f) > MAX_PARAMETERS {
        Err(SkipReason::TooManyParameters)
    } else {
        Ok(())
    }
}

/// The lowercase name of the function a call finds, as far as its own
/// namespace can tell.
pub(super) fn called_name(unit: &CompiledUnit, op: I) -> Option<String> {
    let I::InitCall { function } = op else {
        return None;
    };
    let symbol = unit.symbols.get(function.index())?;
    let name = symbol.fallback.as_ref().unwrap_or(&symbol.name);
    Some(name.trim_start_matches('\\').to_ascii_lowercase())
}

/// Whether variables can be changed by name, or read in a way
/// [`bridge::reads_scope`] does not know. The compiler also says so of a
/// function that asks for its arguments with `func_get_args()`, which the
/// interpreter answers from the waiting frame.
fn reads_names(unit: &CompiledUnit, f: &Function) -> bool {
    let known = |op: &I| {
        matches!(op, I::BuiltinFrame { .. })
            || called_name(unit, *op).is_some_and(|name| {
                let asks = ["func_get_args", "func_get_arg", "func_num_args"];
                asks.contains(&&*name) || bridge::SCOPE_READERS.contains(&&*name)
            })
    };
    let includes = |op: &I| matches!(op, I::Include { .. });
    !f.instructions.iter().any(known)
        || f.instructions.iter().any(includes)
        || writes_names(unit, f)
}

/// [`reads_names`] for `{main}`, which the compiler always marks: any file
/// may be included. That is an exit there, after which its frame has all of
/// its variables again.
fn writes_names(unit: &CompiledUnit, f: &Function) -> bool {
    use phera_bytecode::PathBase;
    let named = |path: &phera_bytecode::Path| matches!(path.base, PathBase::Named(_));
    let reaches = |op: &I| {
        matches!(op, I::Eval { .. } | I::BindDynamicGlobal { .. })
            || called_name(unit, *op).is_some_and(|name| ["extract", "parse_str"].contains(&&*name))
    };
    f.paths.iter().any(named) || f.instructions.iter().any(reaches)
}

/// A function short enough to evaluate inside its callers, and without any
/// effect: if it meets something unusual it is simply called, by PHP's rules.
///
/// The facts tag the ones whose `$this` has an exact class. Reading a slot
/// all subclasses share is just as pure, so a short body is enough here.
pub(super) fn is_leaf(world: &World<'_>, target: FunctionRef) -> bool {
    let Some((unit, f)) = world.function(target) else {
        return false;
    };
    let tagged = world
        .facts(target)
        .is_some_and(|facts| facts.flags.contains(FunctionFlags::INLINE_LEAF));
    (tagged || f.instructions.len() <= MAX_LEAF)
        && f.handlers.is_empty()
        && eligible(unit, f).is_ok()
        && f.parameters
            .iter()
            .all(|p| !p.variadic && !p.has_default && !p.by_reference)
        && f.instructions.iter().all(|op| {
            matches!(
                op,
                I::LoadInt { .. }
                    | I::LoadConst { .. }
                    | I::LoadNull { .. }
                    | I::LoadBool { .. }
                    | I::Move { .. }
                    | I::Clear { .. }
                    | I::Return { .. }
                    | I::ReturnNull
                    | I::CheckReturn { .. }
                    | I::ArrayKeyExists { .. }
                    | I::InLiteralArray { .. }
                    | I::Cast {
                        to: phera_bytecode::CastKind::Bool
                            | phera_bytecode::CastKind::Int
                            | phera_bytecode::CastKind::Float,
                        ..
                    }
                    | I::Unary { .. }
                    | I::Binary { .. }
                    | I::BinaryInt { .. }
                    | I::BuiltinUnary { .. }
                    | I::FetchProp { .. }
                    | I::FetchIndex { .. }
                    | I::Fetch { .. }
                    | I::IssetPath { .. }
                    | I::IssetLocal { .. }
                    | I::JumpIf { .. }
                    | I::JumpIfNot { .. }
                    | I::JumpIfNull { .. }
                    | I::JumpIfNotNull { .. }
                    | I::BinaryBranch { .. }
                    | I::BinaryBranchIf { .. }
                    | I::BinaryIntBranch { .. }
                    | I::BinaryIntBranchIf { .. }
            )
        })
}

impl<'a> Body<'a> {
    pub fn lower(
        world: &'a World<'a>,
        config: &'a Aot2Config,
        compiled: &'a CompiledSet,
        target: FunctionRef,
        mode: Mode,
    ) -> Result<Lowered, SkipReason> {
        let mut body = Self::new(world, config, compiled, target, mode)?;
        let state = body.entry_state();
        body.analyze(state)?;
        body.emit()
    }

    /// What the calls of a function send, as far as it can be lowered.
    pub fn calls_of(
        world: &'a World<'a>,
        config: &'a Aot2Config,
        compiled: &'a CompiledSet,
        target: FunctionRef,
    ) -> Vec<Sent> {
        let Ok(mut body) = Self::new(world, config, compiled, target, Mode::Body) else {
            return Vec::new();
        };
        body.probing = true;
        let state = body.entry_state();
        if body.analyze(state).is_err() {
            return Vec::new();
        }
        let blocks = (body.entry.len(), body.flow.starts.len());
        let Ok(graph) = Graph::new(blocks, &body.edges, body.root) else {
            return Vec::new();
        };
        body.graph = graph;
        body.emitting = true;
        body.tree(body.root);
        body.sent
    }

    /// A body that takes over from the interpreter where a loop starts its
    /// next turn, for a loop that began in the interpreter: in `{main}`, or
    /// in a function whose body left before the loop was over.
    ///
    /// ```text
    /// interpreter: … turn 65536 ─┐ registers     ┌─> …
    /// this body:                 └─> turn 65537 ─┘ where it leaves
    /// ```
    ///
    /// What the registers hold there when the function runs from its start is
    /// not certain here: the interpreter also goes on where a body would have
    /// left. So these types are what the runtime checks, once, on entry.
    pub fn lower_loop(
        world: &'a World<'a>,
        config: &'a Aot2Config,
        compiled: &'a CompiledSet,
        target: FunctionRef,
        pc: u32,
    ) -> Result<Lowered, SkipReason> {
        let mut body = Self::new(world, config, compiled, target, Mode::Body)?;
        // Their variables are references, which no body takes over.
        let binds = |op: &I| matches!(op, I::BindStatic { .. } | I::BindGlobal { .. });
        if body.f.instructions.iter().any(binds) {
            return Err(SkipReason::Captures);
        }
        let step = body
            .flow
            .step_at(phera_bytecode::Target(pc))
            .filter(|&step| body.flow.is_start(step) && body.flow.steps[step].pc == pc)
            .ok_or(SkipReason::Malformed)?;
        if body.flow.open_plans(step).next().is_some() {
            return Err(SkipReason::Malformed);
        }
        let root = body.flow.block_at(step);
        let state = body.entry_state();
        body.probing = true;
        body.analyze(state)?;
        let known = body.entry[root].take();
        body.probing = false;
        let state = body.loop_state(step, known.as_ref());
        body.start = Some(pc);
        body.root = root;
        let locals = body.f.locals.len();
        body.idle = (locals..body.flow.first_iterator)
            .filter(|&slot| !body.flow.live.contains(step, slot))
            .collect();
        let loops = loops(body.f).into_iter();
        body.last = loops
            .filter(|&(start, _)| start == pc)
            .map(|(_, last)| last)
            .next()
            .ok_or(SkipReason::Malformed)?;
        body.entry.fill(None);
        body.edges.clear();
        body.throwers.fill(u32::MAX);
        body.reps.fill(0);
        body.changed.clear();
        let mut state = state;
        body.resume_cells(&mut state, known.as_ref());
        body.analyze(state)?;
        body.emit()
    }

    /// The registers a loop needs, `known` being what they are when the
    /// function ran from its start.
    fn loop_state(&mut self, step: usize, known: Option<&State>) -> State {
        let locals = self.f.locals.len();
        let has_handlers = !self.f.handlers.is_empty();
        (0..self.flow.slots)
            .map(|slot| {
                let is_live = self.flow.live.contains(step, slot);
                let is_iterator = slot >= self.flow.first_iterator;
                if slot >= self.flow.first_pending {
                    return Slot::EMPTY;
                }
                match known.map(|known| known[slot]) {
                    // What an earlier turn left in a temporary is no part of
                    // the loop: whoever starts the body clears it.
                    Some(_) if !is_live && slot >= locals => Slot::EMPTY,
                    // What no way through this code sets may still be set: by
                    // the part that only the interpreter runs.
                    Some(value) if value.rep() == Rep::Empty => value,
                    Some(value) if value == Slot::UNDEF && (is_live || slot >= locals) => value,
                    // Only to be given up; the analysis stopped caring what it is.
                    Some(_) if !is_live => Slot::of(SoundMask(VALUE.0 | SoundMask::UNDEF.0)),
                    // A `catch` clears the temporaries of its `try`, so that
                    // is what keeps them alive here, whatever they hold.
                    Some(_) if has_handlers && slot >= locals && !is_iterator => {
                        Slot::of(SoundMask(VALUE.0 | SoundMask::UNDEF.0))
                    }
                    Some(value) => Slot::typed(value.ty()),
                    None if is_iterator && is_live => Slot::of(SoundMask::RESOURCE),
                    None if is_live || slot < locals => {
                        Slot::of(SoundMask(VALUE.0 | SoundMask::UNDEF.0))
                    }
                    None => Slot::EMPTY,
                }
            })
            .collect()
    }

    fn new(
        world: &'a World<'a>,
        config: &'a Aot2Config,
        compiled: &'a CompiledSet,
        target: FunctionRef,
        mode: Mode,
    ) -> Result<Self, SkipReason> {
        let (unit, f) = world.function(target).ok_or(SkipReason::Malformed)?;
        if !world.is_main(target) {
            eligible(unit, f)?;
        } else if writes_names(unit, f) {
            return Err(SkipReason::DynamicScope);
        }
        if world.is_trait_method(target) {
            return Err(SkipReason::TraitMethod);
        }
        // Each closure object has its own.
        if world.is_closure(target) && !f.statics.is_empty() {
            return Err(SkipReason::Captures);
        }
        let source = world.source(target);
        let is_shadowed = |op: &I| match *op {
            I::InitCall { function } | I::GuardBuiltin { function, .. } => {
                world.namespaced(source.unit.0 as usize, function) == Namespaced::Either
            }
            _ => false,
        };
        if f.instructions.iter().any(is_shadowed) {
            return Err(SkipReason::Shadowed);
        }
        let words = world.program.units[source.unit.0 as usize]
            .words
            .functions
            .get(source.function as usize)
            .ok_or(SkipReason::Malformed)?;
        let owner = world.owner(target).map(|(class, _)| class);
        let home = source.unit.0 as usize;
        let cells = (mode == Mode::Body).then(|| cells::cells_of(world, (home, target, f)));
        let flow = Flow::new(f, words, cells, |plan, steps, cells| {
            let function = (home, f, owner);
            mode == Mode::Body
                && bridge::is_foreign((world, config), function, (plan, steps), cells)
        })?;
        if flow
            .plans
            .iter()
            .any(|plan| plan.args.len() > abi::MAX_ARGUMENTS)
        {
            return Err(SkipReason::TooManyArguments);
        }
        let blocks = flow.starts.len() + f.handlers.len();
        let slots = flow.slots;
        let mut body = Self {
            world,
            config,
            compiled,
            target,
            home: source.unit.0 as usize,
            unit,
            f,
            flow,
            statics: Vec::new(),
            scope: owner,
            is_static: world.is_static(target),
            mode,
            start: None,
            last: u32::MAX,
            root: 0,
            idle: BTreeSet::new(),
            probing: false,
            entry: vec![None; blocks],
            edges: BTreeSet::new(),
            throwers: vec![u32::MAX; f.handlers.len()],
            reps: vec![0; slots],
            changed: BTreeSet::new(),
            emitting: false,
            graph: Graph::default(),
            labels: Labels::default(),
            out: String::new(),
            depth: 0,
            temps: 0,
            current: 0,
            at: 0,
            sites: Vec::new(),
            pending: Vec::new(),
            declines: false,
            exits: false,
            callees: BTreeSet::new(),
            leaves: BTreeSet::new(),
            named: BTreeSet::new(),
            quoted: BTreeSet::new(),
            slow_calls: false,
            worth: Worth::default(),
            targets: None,
            is_cold: false,
            nested: Vec::new(),
            failure: None,
            fallback: None,
            absorbed: None,
            calling: 0,
            sent: Vec::new(),
        };
        body.statics = body.written_statics();
        Ok(body)
    }

    fn entry_state(&mut self) -> State {
        let mut state = vec![Slot::EMPTY; self.flow.slots];
        let locals = self.f.locals.len().min(state.len());
        state[..locals].fill(Slot::UNDEF);
        for (index, slot) in state.iter_mut().enumerate().take(arity(self.f)) {
            *slot = parameter(self.world, self.target, self.f, index);
            slot.owned &= self.mode == Mode::Body;
        }
        self.enter_cells(&mut state);
        state
    }

    /// Finds what every block starts with when the body starts with `state`.
    fn analyze(&mut self, state: State) -> Result<(), SkipReason> {
        for (index, &slot) in state.iter().enumerate() {
            self.note_rep(index, slot);
        }
        self.entry[self.root] = Some(state);
        self.changed.insert(self.root);
        while let Some(block) = self.changed.pop_first() {
            self.out.clear();
            self.block(block);
            if let Some(reason) = self.failure.take_if(|_| !self.probing) {
                return Err(reason);
            }
            self.failure = None;
        }
        self.out.clear();
        self.callees.clear();
        self.leaves.clear();
        self.named.clear();
        self.quoted.clear();
        self.slow_calls = false;
        Ok(())
    }

    fn emit(mut self) -> Result<Lowered, SkipReason> {
        self.graph = Graph::new(
            (self.entry.len(), self.flow.starts.len()),
            &self.edges,
            self.root,
        )?;
        self.emitting = true;
        self.depth = 3;
        self.tree(self.root);
        if let Some(reason) = self.failure {
            return Err(reason);
        }
        let code = std::mem::take(&mut self.out);
        let source = match self.mode {
            Mode::Body => self.render_body(&code)?,
            Mode::Leaf => self.render_leaf(&code),
        };
        let wants = match self.start {
            Some(_) => self
                .wanted()
                .map(|(slot, value)| (self.register(slot), value.ty()))
                .collect(),
            None => Vec::new(),
        };
        let words = match self.start {
            Some(_) => self.reached(),
            None => self.flow.words,
        };
        Ok(Lowered {
            source,
            callees: self.callees,
            leaves: self.leaves,
            named: self.named,
            quoted: self.quoted,
            slow_calls: self.slow_calls,
            words,
            sites: self.sites.len(),
            worth: self.worth,
            wants,
            sent: self.sent,
        })
    }

    // Structured control flow: Ramsey's translation of a reducible graph by
    // its dominator tree. A block that several jumps reach is placed behind a
    // labeled block inside its dominator; a jump to it is a `break`.

    fn tree(&mut self, block: usize) {
        let is_loop = self.graph.is_loop[block];
        if is_loop {
            self.line(&format!("'l{block}: loop {{"));
            self.depth += 1;
            Labels::set(&mut self.labels.loops, block, true);
        }
        // Not taken: a block can be written more than once. Both ways of
        // `either` reach it, or a way is written and then given up for
        // another (`attempt_or`). Every copy needs the labels of its merges.
        let merges = self.graph.merges[block].clone();
        self.within(block, &merges);
        if is_loop {
            Labels::set(&mut self.labels.loops, block, false);
            self.depth -= 1;
            self.line("}");
        }
    }

    fn within(&mut self, block: usize, merges: &[usize]) {
        let Some((&last, rest)) = merges.split_last() else {
            return self.block(block);
        };
        self.line(&format!("'b{last}: {{"));
        self.depth += 1;
        Labels::set(&mut self.labels.merges, last, true);
        self.within(block, rest);
        Labels::set(&mut self.labels.merges, last, false);
        self.depth -= 1;
        self.line("}");
        self.tree(last);
    }

    fn block(&mut self, block: usize) {
        // Blocks nest in the step that jumps to them, which has an account of
        // its own.
        let start = self.out.len();
        let nested = std::mem::take(&mut self.nested);
        let targets = std::mem::take(&mut self.targets);
        let is_cold = std::mem::replace(&mut self.is_cold, false);
        self.steps_of(block);
        self.nested = nested;
        self.nested.push(start..self.out.len());
        self.targets = targets;
        self.is_cold = is_cold;
    }

    fn steps_of(&mut self, block: usize) {
        let Some(mut state) = self.entry[block].clone() else {
            self.failure = Some(SkipReason::Malformed);
            return;
        };
        self.current = block;
        if let Some(handler) = block.checked_sub(self.flow.starts.len()) {
            return self.landing(handler, &mut state);
        }
        let mut index = self.flow.starts[block];
        if !self.covers(self.flow.steps[index].pc) {
            self.at = index;
            return self.decline(&state);
        }
        let depth = self.graph.depth.get(block).copied().unwrap_or(0);
        let share = self.graph.share.get(block).copied().unwrap_or(ONCE);
        let runs = runs(depth, share);
        let mut worth = Worth::default();
        loop {
            self.at = index;
            let mut start = self.out.len();
            self.nested.clear();
            self.targets = None;
            self.passes_sites();
            let first = index;
            let next = if let Some(next) = self.statics_before(&mut state, index) {
                next
            } else if let Some(next) = self.cells_before(&mut state, index) {
                next
            } else if let Some(last) = self.joined_constants(&mut state, index) {
                index = last;
                Next::Continue
            } else if self.statics.is_empty()
                && self.flow.cells.is_empty()
                && let Some((call, next)) = self.borrowed_window(&mut state, index)
            {
                index = call;
                next
            } else {
                self.load_operands(&mut state, index);
                let next = self.step(&mut state, index);
                index = self.absorbed.take().unwrap_or(index);
                next
            };
            if next == Next::Continue {
                self.cells_after(&mut state, first);
            }
            if self.emitting {
                let source = self.world.source(self.target);
                let kernel = self.config.kernels.contains(&source).then_some(self.target);
                let mut text = String::new();
                for nested in &self.nested {
                    text.push_str(&self.out[start..nested.start]);
                    start = nested.end;
                }
                text.push_str(&self.out[start..]);
                worth.step((runs, kernel), &text, self.targets.as_deref());
                // A `throw` or a way out is what rarely happens.
                let ends =
                    matches!(next, Next::Ends) || self.flow.is_start(self.flow.steps[index].next);
                if ends && !self.is_cold {
                    self.worth.add(std::mem::take(&mut worth));
                }
            }
            let next = match next {
                Next::Ends => return,
                Next::Continue => self.flow.steps[index].next,
            };
            if next >= self.flow.steps.len() {
                self.failure = Some(SkipReason::Malformed);
                return;
            }
            if self.flow.is_start(next) {
                return self.goto(&state, next);
            }
            index = next;
        }
    }

    /// Notes that a call in a namespace ran, for which PHP then keeps the
    /// global function it found.
    fn passes_sites(&mut self) {
        let step = self.flow.steps[self.at];
        self.passes_site(step.pc);
        // `json_encode(strlen($text))`: the step is a guard behind a guard.
        if step.at != step.pc {
            self.passes_site(step.at);
        }
    }

    fn passes_site(&mut self, pc: u32) {
        let (I::InitCall { function } | I::GuardBuiltin { function, .. }) =
            self.f.instructions[pc as usize]
        else {
            return;
        };
        if self.world.namespaced(self.home, function) != Namespaced::Global {
            return;
        }
        let source = self.world.source(self.target);
        let is_copy = source != self.target;
        let layout = &self.world.layout;
        let first = match is_copy {
            true => layout.copy_sites[self.target.function as usize],
            false => layout.sites[self.home],
        };
        let site = fallback_sites(self.unit)
            .filter(|&(function, _)| !is_copy || function == source.function)
            .position(|site| site == (source.function, pc));
        if let Some(site) = site {
            self.line(&format!("rt.passes({});", first + site as u32));
        }
    }

    /// Whether an instruction is among those the body has code for.
    fn covers(&self, pc: u32) -> bool {
        pc <= self.last && self.start.is_none_or(|start| start <= pc)
    }

    /// Where an exception arrives: drops what the `try` block had under way
    /// and gives the handler its exception.
    fn landing(&mut self, handler: usize, state: &mut State) {
        let f = self.f;
        let handler_data = &f.handlers[handler];
        let pc = self.throwers[handler];
        self.at = self.flow.steps.partition_point(|step| step.at < pc);
        let caught = handler_data
            .catch
            .and_then(|target| self.flow.step_at(target));
        let kept = |slot: usize| {
            let is_cell = !self.flow.cells.is_empty() && slot >= self.flow.first_cell;
            is_cell
                || slot < self.flow.first_pending
                    && caught.is_some_and(|step| self.flow.live.contains(step, slot))
        };
        let under_way = (self.flow.first_iterator..state.len())
            .filter(|&slot| state[slot].holds() && !kept(slot));
        let abandoned: Vec<usize> = handler_data
            .cleanup
            .iter()
            .map(|reg| reg.index())
            .chain([handler_data.exception.index()])
            .chain(under_way)
            .collect();
        for slot in abandoned {
            if state[slot].can_destruct() {
                let site = self.site_at(state, pc, 0, abi::ShadowFrame::PENDING_EXCEPTION, 0, &[]);
                let leave = self.break_decline(site);
                self.line(&format!("if !release(rt, r{slot}) {{ {leave} }}"));
            } else if state[slot].holds() {
                self.line(&format!("drop_ref(rt, r{slot});"));
            }
            state[slot] = Slot::EMPTY;
        }
        let exception = handler_data.exception.index();
        self.set(
            state,
            exception,
            Slot::of(SoundMask::OBJECT),
            "rt.take_exception()",
        );
        match handler_data
            .catch
            .and_then(|target| self.flow.step_at(target))
        {
            Some(target) => self.goto(state, target),
            None => self.failure = Some(SkipReason::Malformed),
        }
    }

    /// The block that catches an exception thrown at `pc`, if the body itself
    /// does. A `finally` without `catch` is the interpreter's.
    fn handler(&self, pc: u32) -> Option<usize> {
        let handler = landing_of(self.f, pc)?;
        self.f.handlers[handler]
            .catch
            .filter(|target| self.covers(target.0))
            .map(|_| self.flow.starts.len() + handler)
    }

    /// Jumps to a step that starts a block.
    fn goto(&mut self, state: &State, step: usize) {
        let block = self.flow.block_at(step);
        self.goto_block(state, block, Some(step));
    }

    fn goto_block(&mut self, state: &State, block: usize, step: Option<usize>) {
        let from = self.current;
        if !self.emitting {
            self.edges.insert((from, block));
            let mut joined: State = match &self.entry[block] {
                None => state
                    .iter()
                    .enumerate()
                    .map(|(slot, &value)| value.join(value, self.is_live(step, slot), self.world))
                    .collect(),
                Some(old) => old
                    .iter()
                    .zip(state)
                    .enumerate()
                    .map(|(slot, (&old, &new))| old.join(new, self.is_live(step, slot), self.world))
                    .collect(),
            };
            self.join_cells(&mut joined);
            for (slot, &value) in joined.iter().enumerate() {
                self.note_rep(slot, value);
            }
            if self.entry[block].as_ref() != Some(&joined) {
                self.entry[block] = Some(joined);
                self.changed.insert(block);
            }
            return;
        }
        let Some(to) = self.entry[block].clone() else {
            self.failure = Some(SkipReason::Malformed);
            return;
        };
        self.adapt(state, &to);
        if self.graph.order[block] <= self.graph.order[from] {
            let outer = self.at;
            if let Some(step) = step {
                self.at = step;
                self.line("if rt.interrupted() {");
                self.depth += 1;
                self.decline(&to);
                self.depth -= 1;
                self.line("}");
            }
            self.at = outer;
            self.jump_to_label("continue 'l", Labels::has(&self.labels.loops, block), block);
        } else if self.graph.is_merge[block] {
            self.jump_to_label("break 'b", Labels::has(&self.labels.merges, block), block);
        } else {
            let outer = self.at;
            self.tree(block);
            self.at = outer;
            self.current = from;
        }
    }

    /// Writes a jump to the label of a block. Where that label is not around
    /// the jump, Rust would refuse the whole crate; the function is left to
    /// the interpreter instead.
    fn jump_to_label(&mut self, jump: &str, is_open: bool, block: usize) {
        if !is_open {
            self.failure.get_or_insert(SkipReason::LabelOutOfScope);
        }
        self.line(&format!("{jump}{block};"));
    }

    /// Turns the registers of one state into the representations of a state
    /// it was joined into.
    fn adapt(&mut self, state: &State, to: &State) {
        for (slot, (&old, &new)) in state.iter().zip(to).enumerate() {
            if old.literal != LOADED && new.literal == LOADED && new.rep() != Rep::Empty {
                self.line(&format!("r{slot} = rt.constant({});", old.literal));
                continue;
            }
            let absent = old.rep() == Rep::Empty || old == Slot::UNDEF;
            let same = old.rep() == new.rep() && !absent;
            if same || new.rep() == Rep::Empty || new == Slot::UNDEF {
                continue;
            }
            let value = if absent {
                "Aot2Val::UNDEF".to_owned()
            } else {
                self.owned_copy(state, slot)
            };
            self.line(&format!("r{slot} = {value};"));
        }
    }

    fn is_live(&self, step: Option<usize>, slot: usize) -> bool {
        match step {
            Some(step) => self.flow.live.contains(step, slot),
            // At a landing the handler's reads count, which every step it
            // covers has among its own.
            None => self.flow.live.contains(self.at, slot),
        }
    }

    // Text.

    fn line(&mut self, text: &str) {
        for _ in 0..self.depth {
            self.out.push_str("    ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn temp(&mut self) -> String {
        self.temps += 1;
        format!("t{}", self.temps)
    }

    fn note_rep(&mut self, slot: usize, value: Slot) {
        // "Never assigned" is known without looking, so it costs a local
        // that otherwise only holds integers nothing.
        if value.rep() != Rep::Empty && value != Slot::UNDEF {
            self.reps[slot] |= 1 << value.rep() as u8;
        }
    }

    /// The representation of a register that has only one its whole life.
    fn pure(&self, slot: usize) -> Option<Rep> {
        [Rep::Int, Rep::Bool, Rep::Float]
            .into_iter()
            .find(|&rep| self.reps[slot] == 1 << rep as u8)
    }

    /// The register as it is, in its representation.
    fn bare(&self, state: &State, slot: usize) -> String {
        if state[slot] == Slot::UNDEF {
            return "Aot2Val::UNDEF".to_owned();
        }
        match (state[slot].rep(), self.pure(slot)) {
            (Rep::Int, Some(_)) => format!("i{slot}"),
            (Rep::Bool, Some(_)) => format!("b{slot}"),
            (Rep::Float, Some(_)) => format!("f{slot}"),
            (Rep::Int, None) => format!("r{slot}.to_raw_int()"),
            (Rep::Bool, None) => format!("r{slot}.to_raw_bool()"),
            (Rep::Float, None) => format!("r{slot}.to_raw_float()"),
            // Only [`Body::constant_of`] may meet one that is not loaded.
            _ if state[slot].literal != LOADED => format!("compile_error!(\"r{slot}\")"),
            _ => format!("r{slot}"),
        }
    }

    /// Gives a register that stands for a constant its value.
    fn load_text(&mut self, state: &mut State, slot: usize) {
        let literal = state[slot].literal;
        if literal != LOADED {
            let text = match self.literal_word(literal).as_str() {
                "0x0" => format!("rt.constant({literal})"),
                word => format!("Aot2Val({word})"),
            };
            self.line(&format!("r{slot} = {text};"));
            state[slot].literal = LOADED;
        }
    }

    /// Loads what step `index` reads, unless it can do with the constants.
    fn load_operands(&mut self, state: &mut State, index: usize) {
        if state.iter().all(|slot| slot.literal == LOADED) || self.reads_literals(index) {
            return;
        }
        let mut row = vec![0; self.flow.slots.div_ceil(64)];
        self.flow.reads(self.f, index, &mut row);
        for slot in 0..state.len() {
            if row[slot / 64] >> (slot % 64) & 1 != 0 && !self.is_only_key(index, slot) {
                self.load_text(state, slot);
            }
        }
    }

    /// Whether a write only reads a register as the key it writes to, which
    /// [`Self::key`] then takes from the constants.
    fn is_only_key(&self, index: usize, slot: usize) -> bool {
        let Kind::Op(op) = self.flow.steps[index].kind else {
            return false;
        };
        match op {
            I::ArraySet { array, key, src } => {
                key.index() == slot && array.index() != slot && src.index() != slot
            }
            I::AssignPath { path, src } | I::AssignPathFromLocal { path, src, .. } => {
                src.index() != slot
                    && self.f.paths.get(path.index()).is_some_and(|path| {
                        !matches!(path.base, phera_bytecode::PathBase::Register(base)
                            if base.index() == slot)
                            && path.steps.iter().all(|step| match step {
                                phera_bytecode::Step::DynamicProperty(name) => name.index() != slot,
                                _ => true,
                            })
                    })
            }
            _ => false,
        }
    }

    /// Whether the code for a step takes care of registers that stand for a
    /// constant itself.
    fn reads_literals(&self, index: usize) -> bool {
        use phera_bytecode::BinaryOp::{Identical, NotIdentical};
        let Kind::Op(op) = self.flow.steps[index].kind else {
            return false;
        };
        matches!(
            op,
            I::Clear { .. }
                | I::ClearSet { .. }
                | I::Move { .. }
                | I::Assign { .. }
                | I::AssignTake { .. }
                | I::Fetch { .. }
                | I::FetchProp { .. }
                | I::FetchIndex { .. }
                | I::IssetPath { .. }
                | I::Binary {
                    op: Identical | NotIdentical,
                    ..
                }
                | I::BinaryBranch {
                    op: Identical | NotIdentical,
                    ..
                }
                | I::BinaryBranchIf {
                    op: Identical | NotIdentical,
                    ..
                }
        )
    }

    /// Whether a register may stand for a constant. A parameter may not: a
    /// trace reads it from the local.
    fn may_stand(&self, slot: usize) -> bool {
        slot >= self.f.parameters.len()
    }

    /// The bits of a register for a table-described array.
    fn raw(&self, slot: usize) -> String {
        match self.pure(slot) {
            Some(Rep::Int) => format!("Aot2Val::raw_int(i{slot})"),
            Some(Rep::Bool) => format!("Aot2Val::raw_bool(b{slot})"),
            Some(Rep::Float) => format!("Aot2Val::raw_float(f{slot})"),
            _ => format!("r{slot}"),
        }
    }

    /// Stores `text`, which has `value`'s representation, in an empty
    /// register.
    fn set(&mut self, state: &mut State, slot: usize, value: Slot, text: &str) {
        self.note_rep(slot, value);
        state[slot] = value;
        // Readers know this from the state, and a register that never holds
        // anything else has no local.
        if value == Slot::UNDEF {
            return;
        }
        // What a step computes can already be in the right place.
        let place = match value.rep() {
            Rep::Int => format!("i{slot}"),
            Rep::Bool => format!("b{slot}"),
            Rep::Float => format!("f{slot}"),
            _ => format!("r{slot}"),
        };
        if text == place {
            return;
        }
        let line = match (value.rep(), self.pure(slot)) {
            (Rep::Int, Some(_)) => format!("i{slot} = {text};"),
            (Rep::Bool, Some(_)) => format!("b{slot} = {text};"),
            (Rep::Float, Some(_)) => format!("f{slot} = {text};"),
            (Rep::Int, None) => format!("r{slot} = Aot2Val::raw_int({text});"),
            (Rep::Bool, None) => format!("r{slot} = Aot2Val::raw_bool({text});"),
            (Rep::Float, None) => format!("r{slot} = Aot2Val::raw_float({text});"),
            _ => format!("r{slot} = {text};"),
        };
        self.line(&line);
    }

    /// The register's value as a borrowed `Aot2Val`, and the name of a box
    /// made for it, which the caller drops.
    fn boxed(&mut self, state: &State, operand: Operand) -> (String, Option<String>) {
        let slot = match operand {
            Operand::Int(value) => return (format!("Aot2Val::small({value})"), None),
            Operand::Reg(slot) => slot,
        };
        let bare = self.bare(state, slot);
        match state[slot].rep() {
            Rep::Empty => ("Aot2Val::UNDEF".to_owned(), None),
            Rep::Boxed => (bare, None),
            Rep::Bool => (format!("Aot2Val::bool({bare})"), None),
            Rep::Float => (format!("Aot2Val::float({bare})"), None),
            Rep::Int => {
                let temp = self.temp();
                self.line(&format!("let {temp} = box_int(rt, {bare});"));
                (temp.clone(), Some(temp))
            }
        }
    }

    fn drop_boxes(&mut self, boxes: &[Option<String>]) {
        for name in boxes.iter().flatten() {
            self.line(&format!("drop_ref(rt, {name});"));
        }
    }

    /// An expression for a value the receiver owns, leaving the register as
    /// it is.
    fn owned_copy(&self, state: &State, slot: usize) -> String {
        let bare = self.bare(state, slot);
        match state[slot].rep() {
            Rep::Empty => "Aot2Val::UNDEF".to_owned(),
            Rep::Int => format!("box_int(rt, {bare})"),
            Rep::Bool => format!("Aot2Val::bool({bare})"),
            Rep::Float => format!("Aot2Val::float({bare})"),
            Rep::Boxed if state[slot].counted => format!("own(rt, {bare})"),
            Rep::Boxed => bare,
        }
    }

    /// `text`, an owned `Aot2Val`, converted to `value`'s representation.
    fn unbox(value: Slot, text: &str) -> String {
        match value.rep() {
            Rep::Int => format!("take_int(rt, {text})"),
            Rep::Bool => format!("{text}.is_true()"),
            Rep::Float => format!("{text}.as_float()"),
            _ => text.to_owned(),
        }
    }

    /// Records that a register's value is also of type `mask` from here on.
    fn narrow(&mut self, state: &mut State, slot: usize, mask: SoundMask) {
        let old = state[slot];
        let mask = SoundMask(old.mask.0 & mask.0);
        if mask == SoundMask::NONE || mask == old.mask {
            return;
        }
        let new = Slot {
            mask,
            counted: old.counted && mask.intersects(COUNTED),
            owned: old.owned,
            class: old.class,
            literal: old.literal,
            byte: old.byte,
        };
        if new.rep() == old.rep() {
            state[slot] = new;
            return;
        }
        let text = if old.owned || new.rep() != Rep::Int {
            Self::unbox(new, &format!("r{slot}"))
        } else {
            format!("as_int(rt, r{slot})")
        };
        self.set(state, slot, new, &text);
    }

    /// Leaves when a variable that may be unassigned is: PHP warns.
    fn defined(&mut self, state: &mut State, slot: usize) {
        if state[slot].may_be(SoundMask::UNDEF) {
            let bare = self.bare(state, slot);
            self.decline_if(state, &format!("{bare}.is_undef()"));
            self.narrow(state, slot, VALUE);
        }
    }

    // Exits.

    /// Where the interpreter goes on when this step leaves. Nothing made
    /// the references of a native call yet, so that repeats from the first.
    fn pc(&self) -> u32 {
        let at = self.at;
        let made = self.flow.references.iter();
        let first = made
            .filter(|bound| bound.make < at && at < bound.call)
            .fold(at, |first, bound| first.min(bound.make));
        self.flow.steps[first].at
    }

    fn site(&mut self, state: &State) -> usize {
        self.site_at(state, self.pc(), 0, 0, 0, &[])
    }

    fn site_at(
        &mut self,
        state: &State,
        pc: u32,
        callee: u32,
        flags: u32,
        take: u32,
        taken: &[usize],
    ) -> usize {
        if !self.emitting || self.mode == Mode::Leaf {
            return 0;
        }
        let pending = self.pending_text(state);
        let pending = match self.pending.iter().position(|text| *text == pending) {
            Some(index) => index,
            None => {
                self.pending.push(pending);
                self.pending.len() - 1
            }
        };
        let draft = SiteDraft {
            pc,
            callee,
            flags,
            take,
            state: state.clone(),
            taken: taken.to_vec(),
            pending,
        };
        if let Some(index) = self.sites.iter().position(|site| *site == draft) {
            return index;
        }
        self.sites.push(draft);
        self.sites.len() - 1
    }

    /// The calls under construction, as a Rust slice literal.
    fn pending_text(&self, state: &State) -> String {
        let place = |arg: &Arg| match *arg {
            Arg::Reg { reg, take: false } => format!("PendingValue::Copy({reg})"),
            Arg::Reg { reg, take: true } => format!("PendingValue::Move({reg})"),
            Arg::Slot { slot, .. } | Arg::Path { slot, .. } => {
                // A slot's reference is the pending call's own.
                debug_assert!(slot < state.len());
                format!("PendingValue::Slot({slot})")
            }
            Arg::Const(id) => format!("PendingValue::Constant({})", self.constant_id(id)),
        };
        let mut text = String::new();
        for plan in self.flow.open_plans(self.at) {
            let sent = plan.sends.iter().filter(|&&send| send < self.at).count();
            let args: Vec<String> = plan.args[..sent].iter().map(place).collect();
            let receiver = plan
                .receiver
                .as_ref()
                .map_or("PendingValue::None".to_owned(), place);
            let _ = write!(
                text,
                "PendingCall {{ init_pc: {}, receiver: {receiver}, args: &[{}] }}, ",
                self.flow.init_pc(plan),
                args.join(", ")
            );
        }
        text.trim_end_matches(", ").to_owned()
    }

    /// The statement that leaves at `site` without having had an effect.
    fn break_decline(&mut self, site: usize) -> String {
        if let Some(label) = self.fallback {
            return format!("break 'q{label};");
        }
        self.declines = true;
        match self.mode {
            Mode::Body => format!("break 'd {site};"),
            Mode::Leaf => "return None;".to_owned(),
        }
    }

    fn decline(&mut self, state: &State) {
        if let Some(label) = self.fallback {
            return self.line(&format!("break 'q{label};"));
        }
        let site = self.site(state);
        if self.mode == Mode::Leaf {
            for (slot, value) in state.iter().enumerate() {
                if value.holds() {
                    self.line(&format!("let _ = release(rt, r{slot});"));
                }
            }
        }
        let text = self.break_decline(site);
        self.line(&text);
    }

    fn nested_decline(&mut self, state: &State) {
        self.depth += 1;
        self.decline(state);
        self.depth -= 1;
    }

    fn decline_if(&mut self, state: &State, condition: &str) {
        self.line(&format!("if {condition} {{"));
        self.nested_decline(state);
        self.line("}");
    }

    /// The statement that leaves at `site` with `exit`.
    fn break_exit(&mut self, site: usize, exit: &str) -> String {
        self.exits = true;
        format!("break 'x ({site}, {exit});")
    }

    /// Gives up a register's value before the instruction has an effect.
    fn release(&mut self, state: &mut State, slot: usize) {
        if state[slot].can_destruct() {
            self.decline_if(state, &format!("!release(rt, r{slot})"));
        } else if state[slot].holds() {
            self.line(&format!("drop_ref(rt, r{slot});"));
        }
        state[slot] = Slot::EMPTY;
    }

    /// Replaces a register's value by `text`, a name or constant computed
    /// already. A destructor of the old value is the interpreter's, so then
    /// the new value is given up again.
    fn replace(&mut self, state: &mut State, slot: usize, value: Slot, text: &str) {
        if state[slot].can_destruct() {
            self.line(&format!("if !release(rt, r{slot}) {{"));
            self.depth += 1;
            if value.holds() {
                self.line(&format!("let _ = release(rt, {text});"));
            }
            self.decline(state);
            self.depth -= 1;
            self.line("}");
        } else if state[slot].holds() {
            self.line(&format!("drop_ref(rt, r{slot});"));
        }
        self.set(state, slot, value, text);
    }

    fn is_temp(&self, slot: usize) -> bool {
        slot >= self.f.locals.len()
    }

    fn constant_id(&self, id: phera_bytecode::ConstId) -> u32 {
        self.world.layout.constants[self.home] + id.0
    }

    fn name_id(&self, id: phera_bytecode::NameId) -> u32 {
        self.world.layout.names[self.home] + id.0
    }

    fn symbol_id(&self, id: SymbolId) -> u32 {
        self.world.layout.symbols[self.home] + id.0
    }

    /// The running function's dense number.
    fn func(&self) -> u32 {
        self.world.layout.function_id(self.target)
    }

    /// A class operand for a helper, or `None` for a word like `self` in a
    /// closure, whose class is not known here.
    fn class_operand(&mut self, state: &State, class: SymbolId) -> Option<String> {
        let dense = |class: ClassRef| format!("DENSE_CLASS | {}", class.0);
        match self.class_word(class) {
            None => {
                let name = &self.unit.symbols.get(class.index())?.name;
                let known = self.world.named_class(name).map(dense);
                Some(known.unwrap_or_else(|| self.symbol_id(class).to_string()))
            }
            Some("self") => self.scope.map(dense),
            Some("parent") => self.world.class(self.scope?).parent.map(dense),
            Some(_) => self.called_class(state),
        }
    }

    /// The class `static` means, as a class operand.
    fn called_class(&mut self, state: &State) -> Option<String> {
        let scope = self.scope?;
        if self.is_static {
            return Some("DENSE_CLASS | this".to_owned());
        }
        if let ClassBound::Exact(class) = self.world.this_type(Some(scope)).class {
            return Some(format!("DENSE_CLASS | {}", class.0));
        }
        let temp = self.temp();
        self.line(&format!("let {temp} = rt.this_value(this);"));
        self.line(&format!("let {temp} = rt.class_of({temp});"));
        self.decline_if(state, &format!("{temp} == NO_CLASS"));
        Some(format!("DENSE_CLASS | {temp}"))
    }

    /// The name of the generated function.
    fn name(&self) -> String {
        match self.start {
            Some(pc) => loop_name(self.target, pc),
            None => body_name(self.target),
        }
    }

    fn static_name(&self) -> String {
        self.name().to_uppercase()
    }

    /// Steps in blocks that this body can come to.
    fn reached(&self) -> usize {
        let ends = self.flow.starts.iter().skip(1).copied();
        let ends = ends.chain([self.flow.steps.len()]);
        let blocks = self.flow.starts.iter().zip(ends).zip(&self.entry);
        blocks
            .filter(|(_, entry)| entry.is_some())
            .map(|((start, end), _)| end - start)
            .sum()
    }

    /// The registers a body that starts at a loop takes over.
    fn wanted(&self) -> impl Iterator<Item = (usize, Slot)> {
        let state = self.entry[self.root].iter().flatten().copied();
        state
            .enumerate()
            .filter(|&(_, value)| value.rep() != Rep::Empty && value != Slot::UNDEF)
            .filter(|(slot, _)| !self.idle.contains(slot))
    }

    /// The parameters as `enter` and the slow calls take them.
    fn parameters(&self) -> String {
        let place = |local| match self.cell(local) {
            Some(cell) => format!("shown_cell(r{cell}, {})", self.raw(local)),
            None => self.raw(local),
        };
        let list: Vec<String> = (0..self.f.parameters.len()).map(place).collect();
        format!("&[{}]", list.join(", "))
    }

    // The finished text.

    fn signature(&self) -> (String, String) {
        let mut parameters = String::new();
        let mut locals = String::new();
        for index in 0..arity(self.f) {
            let slot = parameter(self.world, self.target, self.f, index);
            let _ = write!(parameters, ", a{index}: {}", parameter_type(slot));
        }
        for slot in 0..self.flow.slots {
            if self.reps[slot] == 0 {
                continue;
            }
            // A reference starts in a slot of its own.
            let place = slot.checked_sub(self.flow.first_cell);
            let given = place.and_then(|place| self.flow.cells.get(place));
            let given = given.copied().filter(|&local| self.takes_reference(local));
            if let Some(local) = given {
                let _ = writeln!(locals, "    let mut r{slot} = a{local};");
                continue;
            }
            let argument = (slot < arity(self.f) && !self.takes_reference(slot))
                .then(|| parameter(self.world, self.target, self.f, slot));
            let (name, start) = match self.pure(slot) {
                Some(Rep::Int) => ("i", "0i64".to_owned()),
                Some(Rep::Bool) => ("b", "false".to_owned()),
                Some(Rep::Float) => ("f", "0f64".to_owned()),
                _ => (
                    "r",
                    match argument.map(Slot::rep) {
                        Some(Rep::Int) => format!("Aot2Val::raw_int(a{slot})"),
                        Some(Rep::Bool) => format!("Aot2Val::raw_bool(a{slot})"),
                        Some(Rep::Float) => format!("Aot2Val::raw_float(a{slot})"),
                        _ => "Aot2Val::UNDEF".to_owned(),
                    },
                ),
            };
            let start = match argument {
                Some(_) if !start.contains('(') => format!("a{slot}"),
                _ => start,
            };
            let _ = writeln!(locals, "    let mut {name}{slot} = {start};");
        }
        (parameters, locals)
    }

    fn render_leaf(&self, code: &str) -> String {
        let (parameters, locals) = self.signature();
        let result = match result_of(self.world, self.f, self.target).rep() {
            Rep::Int => "i64",
            Rep::Bool => "bool",
            Rep::Float => "f64",
            _ => "Aot2Val",
        };
        format!(
            "/// {} inside its callers.\n#[inline(always)]\npub fn {}_leaf<R: Aot2Runtime>(rt: &mut R, this: u32{parameters}) -> Option<{result}> {{\n{locals}{code}}}\n",
            doc(&self.f.name),
            body_name(self.target)
        )
    }

    /// The first lines of a body that starts at a loop: it takes the
    /// registers from an array, in the order of [`Body::wanted`].
    fn loop_head(&self) -> String {
        let wanted: Vec<_> = self.wanted().collect();
        let names: Vec<String> = wanted.iter().map(|(slot, _)| format!("a{slot}")).collect();
        let mut text = format!(
            "/// {}, from a loop on\n#[inline(never)]\npub fn {}<R: Aot2Runtime>(rt: &mut R, this: u32, regs: &[Aot2Val]) -> Aot2Exit {{\n    let &[{}] = regs else {{ return Aot2Exit::DECLINED }};\n",
            doc(&self.f.name),
            self.name(),
            names.join(", ")
        );
        for slot in 0..self.flow.slots {
            if self.reps[slot] == 0 {
                continue;
            }
            let given = wanted.iter().find(|(wanted, _)| *wanted == slot);
            let given = given.map(|&(_, value)| {
                let word = Self::unbox(value, &format!("a{slot}"));
                (value.rep(), word)
            });
            let (name, start) = match (self.pure(slot), given) {
                (Some(Rep::Int), given) => ("i", given.map_or("0i64".to_owned(), |it| it.1)),
                (Some(Rep::Bool), given) => ("b", given.map_or("false".to_owned(), |it| it.1)),
                (Some(Rep::Float), given) => ("f", given.map_or("0f64".to_owned(), |it| it.1)),
                (_, None) => ("r", "Aot2Val::UNDEF".to_owned()),
                (_, Some((rep, word))) => (
                    "r",
                    match rep {
                        Rep::Int => format!("Aot2Val::raw_int({word})"),
                        Rep::Bool => format!("Aot2Val::raw_bool({word})"),
                        Rep::Float => format!("Aot2Val::raw_float({word})"),
                        _ => word,
                    },
                ),
            };
            let _ = writeln!(text, "    let mut {name}{slot} = {start};");
        }
        text
    }

    fn render_body(&self, code: &str) -> Result<String, SkipReason> {
        let arity = arity(self.f);
        let mut text = if self.start.is_some() {
            self.loop_head()
        } else {
            let (parameters, locals) = self.signature();
            let mut text = format!(
                "/// {}\n#[inline(never)]\npub fn {}_a{arity}<R: Aot2Runtime>(rt: &mut R, this: u32{parameters}) -> Aot2Exit {{\n{locals}",
                doc(&self.f.name),
                self.name(),
            );
            text.push_str(&self.switch_off_check());
            text
        };
        let entry = match self.start {
            Some(_) => String::new(),
            None => self.entry_wrapper(),
        };
        if self.sites.is_empty() {
            let _ = write!(text, "{code}}}\n{entry}");
            return Ok(text);
        }
        // Dense numbers for the registers any site mentions. Parameters come
        // first: the shadow stack reads them by position.
        let mut slots: Vec<usize> = (0..arity).collect();
        for slot in arity..self.flow.slots {
            let used = |site: &SiteDraft| {
                site.state[slot].rep() != Rep::Empty && site.state[slot] != Slot::UNDEF
            };
            if self.sites.iter().any(used) {
                slots.push(slot);
            }
        }
        // Behind its register: the interpreter gets the reference.
        debug_assert!(slots.is_sorted());
        let is_wide = |&slot: &usize| slot >= usize::from(abi::CELL);
        if slots.len() > abi::MAX_SLOTS || slots.iter().any(is_wide) {
            return Err(SkipReason::TooManySlots(slots.len() as u32));
        }
        // A trace reads the word of a reference as one.
        let is_raw = |site: &SiteDraft| {
            (0..arity).any(|local| {
                let rep = site.state[local].rep();
                self.bound(&site.state, local).is_some() && !matches!(rep, Rep::Boxed | Rep::Empty)
            })
        };
        if self.sites.iter().any(is_raw) {
            return Err(SkipReason::ReferenceParameter);
        }
        let registers: Vec<String> = slots.iter().map(|&slot| self.raw(slot)).collect();
        let registers = registers.join(", ");
        let table = self.static_name();
        match (self.declines, self.exits) {
            (true, true) => {
                let _ = write!(
                    text,
                    "    let (site, exit) = 'x: {{\n        let site: u32 = 'd: {{\n{code}        }};\n        (site, Aot2Exit::DECLINED)\n    }};\n    leave(rt, &{table}, site, this, exit, &[{registers}])\n}}\n"
                );
            }
            (true, false) => {
                let _ = write!(
                    text,
                    "    let site: u32 = 'd: {{\n        {{\n{code}        }}\n    }};\n    deopt(rt, &{table}, site, this, Aot2Exit::DECLINED, &[{registers}])\n}}\n"
                );
            }
            (false, _) => {
                let _ = write!(
                    text,
                    "    let (site, exit): (u32, Aot2Exit) = 'x: {{\n        {{\n{code}        }}\n    }};\n    leave(rt, &{table}, site, this, exit, &[{registers}])\n}}\n"
                );
            }
        }
        text.push_str(&entry);
        text.push_str(&self.render_table(&slots));
        Ok(text)
    }

    /// An observing body that left too often is called through the
    /// interpreter, even by the compiled callers that call it directly.
    /// Their frames wait on the shadow stack, as for any slow call.
    fn switch_off_check(&self) -> String {
        // The runtime looks before it enters a closure, and is the only one
        // that does.
        let observes = self
            .compiled
            .get(&self.target)
            .is_some_and(|it| it.observes);
        if !observes || self.world.is_closure(self.target) {
            return String::new();
        }
        let table = self.static_name();
        let mut boxed = Vec::new();
        let mut drops = String::new();
        for index in 0..arity(self.f) {
            let slot = parameter(self.world, self.target, self.f, index);
            boxed.push(match slot.rep() {
                Rep::Int => {
                    let _ = writeln!(drops, "        drop_ref(rt, t[{index}]);");
                    format!("box_int(rt, a{index})")
                }
                Rep::Bool => format!("Aot2Val::bool(a{index})"),
                Rep::Float => format!("Aot2Val::float(a{index})"),
                _ => format!("a{index}"),
            });
        }
        format!(
            "    if rt.is_switched_off({table}.func_id) {{\n        let t = [{}];\n        if let Some(exit) = enter_off(rt, &{table}, this, &t) {{ return exit; }}\n{drops}    }}\n",
            boxed.join(", ")
        )
    }

    /// The entry the interpreter uses: one value per parameter, `UNDEF` for
    /// an optional one that was not passed.
    fn entry_wrapper(&self) -> String {
        let name = body_name(self.target);
        let arity = arity(self.f);
        let names: Vec<String> = (0..arity).map(|index| format!("a{index}")).collect();
        let mut text = format!(
            "pub fn {name}<R: Aot2Runtime>(rt: &mut R, this: u32, args: &[Aot2Val]) -> Aot2Exit {{\n    let &[{}] = args else {{ return Aot2Exit::DECLINED }};\n",
            names.join(", ")
        );
        for index in 0..arity {
            let slot = parameter(self.world, self.target, self.f, index);
            if slot.rep() != Rep::Boxed {
                let value = Self::unbox(slot, &format!("a{index}"));
                let _ = writeln!(text, "    let a{index} = {value};");
            }
        }
        let args: String = names.iter().map(|name| format!(", {name}")).collect();
        let _ = write!(text, "    {name}_a{arity}(rt, this{args})\n}}\n");
        text
    }

    fn render_table(&self, slots: &[usize]) -> String {
        let bits = |state: &State, test: &dyn Fn(Slot) -> bool| -> abi::SlotMask {
            slots
                .iter()
                .enumerate()
                .filter(|&(_, &slot)| test(state[slot]))
                .fold(abi::SlotMask::EMPTY, |mut bits, (dense, _)| {
                    bits.insert(dense);
                    bits
                })
        };
        let mut reps: Vec<(abi::RepSet, Vec<(u16, u32)>)> = Vec::new();
        let mut sites = String::new();
        for site in &self.sites {
            // A trace asks for the parameters at their own places.
            let is_shown = |slot: usize| {
                slot < self.f.parameters.len() && self.bound(&site.state, slot).is_some()
            };
            let mut boxed = bits(&site.state, &|slot| {
                slot.rep() == Rep::Boxed && slot != Slot::UNDEF && slot.literal == LOADED
            });
            for (dense, _) in slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| is_shown(**slot))
            {
                boxed.insert(dense);
            }
            let set = abi::RepSet {
                boxed,
                int: bits(&site.state, &|slot| slot.rep() == Rep::Int),
                boolean: bits(&site.state, &|slot| slot.rep() == Rep::Bool),
                float: bits(&site.state, &|slot| slot.rep() == Rep::Float),
                literals: &[],
            };
            let literals = slots.iter().zip(0..).filter_map(|(&slot, dense)| {
                let literal = site.state[slot].literal;
                (literal != LOADED).then_some((dense, literal))
            });
            let set = (set, literals.collect());
            let index = match reps.iter().position(|known| *known == set) {
                Some(index) => index,
                None => {
                    reps.push(set);
                    reps.len() - 1
                }
            };
            let mut taken = abi::SlotMask::EMPTY;
            for (dense, slot) in slots.iter().enumerate() {
                if site.taken.contains(slot) {
                    taken.insert(dense);
                }
            }
            let _ = writeln!(
                sites,
                "        Aot2Site::new({}, {}, {}, {}, {index}, {}, {}, {}),",
                site.pc,
                site.callee,
                site.flags,
                site.take,
                site.pending,
                bits(&site.state, &Slot::holds).text(),
                taken.text(),
            );
        }
        let mut sets = String::new();
        for (set, literals) in &reps {
            let _ = writeln!(
                sets,
                "        RepSet {{ boxed: {}, int: {}, boolean: {}, float: {}, literals: &{literals:?} }},",
                set.boxed.text(),
                set.int.text(),
                set.boolean.text(),
                set.float.text()
            );
        }
        let pending: Vec<String> = self
            .pending
            .iter()
            .map(|text| format!("&[{text}]"))
            .collect();
        let mut flags = 0;
        if self.is_static {
            flags |= abi::ShadowFrame::STATIC_CLASS;
        }
        if self.world.is_closure(self.target) {
            flags |= abi::ShadowFrame::CLOSURE;
        }
        let registers: Vec<usize> = slots.iter().map(|&slot| self.register(slot)).collect();
        format!(
            "static {}: Aot2Fn = Aot2Fn {{\n    func_id: {},\n    frame_flags: {flags},\n    params: {},\n    slots: &{registers:?},\n    sites: &[\n{sites}    ],\n    reps: &[\n{sets}    ],\n    pending: &[{}],\n    statics: &{:?},\n}};\n",
            self.static_name(),
            self.world.layout.function_id(self.target),
            self.f.parameters.len(),
            pending.join(", "),
            self.statics.iter().map(|it| it.row()).collect::<Vec<_>>()
        )
    }
}

/// The abstract value a call to `target` answers with.
fn result_of(world: &World<'_>, f: &Function, target: FunctionRef) -> Slot {
    if f.is_generator || f.returns_reference {
        return Slot::VALUE;
    }
    if f.return_type.is_some() {
        return Slot::typed(world.declared_in(target, f.return_type));
    }
    match world.facts(target) {
        Some(facts)
            if facts.returns.mask.intersects(VALUE)
                && world
                    .program
                    .facts
                    .audit
                    .holds
                    .contains(facts.flags.type_needs()) =>
        {
            Slot::typed(SoundType {
                mask: SoundMask(facts.returns.mask.0 & VALUE.0),
                class: facts.returns.class,
            })
        }
        _ => Slot::VALUE,
    }
}

/// A PHP name as the text of a doc comment.
fn doc(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!("`{safe}`")
}
