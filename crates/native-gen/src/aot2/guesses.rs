//! What parameters hold although nothing declares it.
//!
//! ```php
//! function change($other) { $other->number = 1; }   // nothing says `Node`
//! $a->change($b); $b->change($a);                   // every caller does
//! ```
//!
//! A body whose parameter is known to be a `Node` writes a slot, and one that
//! is told nothing looks a name up. So the type all callers agree on is taken
//! for the parameter's, and then has to be true: a call in compiled code goes
//! straight to the body only where the argument certainly has that type, and
//! every other call comes through the runtime, which looks at the arguments
//! first ([`phera_vm::aot2::ProgramTables::wants`]) and leaves the call to the
//! interpreter when one is something else. A wrong guess costs time, never a
//! wrong answer.
//!
//! What a caller sends can itself depend on a guess, as in a recursive
//! function. The first round believes the callers that know what they send,
//! the next ones ask everybody again and only widen a guess or give it up.

use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::facts::{ClassBound, FunctionRef, SoundMask, SoundType};
use phera_bytecode::{Function, Instruction as I, Parameter, SymbolId};

use super::resolve::{Callee, World};

/// Rounds that may still add a guess, and all of them. Each lowers the whole
/// program once.
const ADDING: usize = 2;
pub(super) const ROUNDS: usize = 8;

/// A parameter of a function.
type Place = (FunctionRef, usize);

/// Who a call in the program reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Reached {
    Function(FunctionRef),
    /// The same, but it is only made here: these are the values the closure
    /// finds behind its parameters.
    Captures(FunctionRef),
    /// Any method of this lowercase name.
    Method(Box<str>),
}

/// One call, as far as its caller can tell.
#[derive(Debug, Clone)]
pub(super) struct Sent {
    /// The instruction that names the callee.
    pub pc: u32,
    pub callee: Reached,
    /// `None`: anything.
    pub args: Option<Vec<SoundType>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Guesses {
    parameters: BTreeMap<Place, SoundType>,
    /// Given up.
    banned: BTreeSet<Place>,
}

impl Guesses {
    pub fn parameter(&self, function: FunctionRef, index: usize) -> Option<SoundType> {
        self.parameters.get(&(function, index)).copied()
    }

    /// The parameters of `function` with a guess.
    pub fn of(&self, function: FunctionRef) -> impl Iterator<Item = (usize, SoundType)> {
        let range = (function, 0)..=(function, usize::MAX);
        let found = self.parameters.range(range);
        found.map(|(&(_, index), &ty)| (index, ty))
    }

    /// The guesses after a round in which these calls were seen.
    pub fn next(&self, world: &World<'_>, round: usize, calls: &[Sent]) -> Self {
        let methods = methods_by_name(world);
        let mut arriving: BTreeMap<Place, Vec<Option<SoundType>>> = BTreeMap::new();
        for call in calls {
            let targets = match &call.callee {
                Reached::Function(function) | Reached::Captures(function) => {
                    std::slice::from_ref(function)
                }
                Reached::Method(name) => methods.get(name).map_or(&[][..], Vec::as_slice),
            };
            for &target in targets {
                let Some((_, f)) = world.function(target) else {
                    continue;
                };
                if is_called_by_runtime(&f.name) {
                    continue;
                }
                let first = match call.callee {
                    Reached::Captures(_) => f.parameters.len(),
                    _ => 0,
                };
                for index in first..super::lower::arity(f) {
                    let is_taken = |it: &Parameter| it.by_reference || it.variadic;
                    let is_captured = world.references(target, f) >> index.min(63) & 1 != 0;
                    if is_captured || f.parameters.get(index).is_some_and(is_taken) {
                        continue;
                    }
                    let given = match &call.args {
                        None => None,
                        Some(args) => match args.get(index - first) {
                            None => continue,
                            Some(&given) => {
                                let declared = world.declared_parameter(target, f, index);
                                arrival(world, given, declared)
                            }
                        },
                    };
                    arriving.entry((target, index)).or_default().push(given);
                }
            }
        }
        let mut next = self.clone();
        for (place, given) in arriving {
            if next.banned.contains(&place) {
                continue;
            }
            let Some((_, f)) = world.function(place.0) else {
                continue;
            };
            let declared = world.declared_parameter(place.0, f, place.1);
            let known = self.parameters.get(&place).copied();
            let is_guess = |ty: SoundType| is_useful(world, ty, declared);
            let all = |types: &mut dyn Iterator<Item = SoundType>| {
                types
                    .reduce(|a, b| world.either(a, b))
                    .map(|ty| settled(world, ty))
            };
            let guess = match known {
                None if round < ADDING => {
                    let sure = given.iter().copied().flatten();
                    match all(&mut sure.filter(|&ty| is_guess(settled(world, ty)))) {
                        None => continue,
                        // Somebody sends anything at all, and knows it.
                        Some(_) if given.contains(&None) => None,
                        guess => guess,
                    }
                }
                None => continue,
                Some(_) if given.contains(&None) => None,
                Some(known) => all(&mut given.into_iter().flatten().chain([known])),
            };
            match guess.filter(|&ty| is_guess(ty)) {
                Some(ty) => _ = next.parameters.insert(place, ty),
                None => {
                    next.parameters.remove(&place);
                    next.banned.insert(place);
                }
            }
        }
        next
    }
}

/// The type an argument has in the callee, once it passed the declared one.
/// `None` when it cannot pass.
pub(super) fn arrival(
    world: &World<'_>,
    given: SoundType,
    declared: SoundType,
) -> Option<SoundType> {
    let mut mask = SoundMask(given.mask.0 & declared.mask.0);
    if given.mask.contains(SoundMask::INT)
        && declared.mask.contains(SoundMask::FLOAT)
        && !declared.mask.contains(SoundMask::INT)
    {
        mask = mask.union(SoundMask::FLOAT);
    }
    let class = match (given.class, declared.class) {
        _ if !mask.intersects(SoundMask::OBJECT) => ClassBound::Any,
        (given, ClassBound::Any) => given,
        (
            ClassBound::Exact(class) | ClassBound::Within(class),
            ClassBound::Exact(base) | ClassBound::Within(base),
        ) if world.derives(class, base) => given.class,
        (_, declared) => declared,
    };
    (mask != SoundMask::NONE).then_some(SoundType { mask, class })
}

/// Whether every value of type `a` is one of type `b`.
pub(super) fn is_within(world: &World<'_>, a: SoundType, b: SoundType) -> bool {
    b.mask.contains(a.mask)
        && (!a.mask.intersects(SoundMask::OBJECT)
            || match (a.class, b.class) {
                (_, ClassBound::Any) => true,
                (ClassBound::Exact(a), ClassBound::Exact(b)) => a == b,
                (ClassBound::Exact(a) | ClassBound::Within(a), ClassBound::Within(b)) => {
                    world.derives(a, b)
                }
                _ => false,
            })
}

/// Without what a caller knows by accident: the only class it creates may
/// have others below it, and one constant is not the kind.
fn settled(world: &World<'_>, ty: SoundType) -> SoundType {
    let mut mask = ty.mask;
    if mask.intersects(SoundMask::BOOL) {
        mask = mask.union(SoundMask::BOOL);
    }
    let class = match ty.class {
        ClassBound::Exact(class) | ClassBound::Within(class) => world.instance_type(class).class,
        ClassBound::Any => ClassBound::Any,
    };
    SoundType { mask, class }
}

/// A guess is one kind of value, and says more than the declaration.
fn is_useful(world: &World<'_>, ty: SoundType, declared: SoundType) -> bool {
    let is_one_kind = match ty.mask {
        SoundMask::INT
        | SoundMask::FLOAT
        | SoundMask::BOOL
        | SoundMask::STRING
        | SoundMask::ARRAY => true,
        mask => {
            let kinds = SoundMask(mask.0 & !SoundMask::NULL.0);
            kinds == SoundMask::OBJECT && ty.class != ClassBound::Any
        }
    };
    is_one_kind && !is_within(world, declared, ty)
}

/// The runtime calls these with whatever the script has at hand.
fn is_called_by_runtime(name: &str) -> bool {
    let name = short_name(name).to_ascii_lowercase();
    name.starts_with("__") && name != "__construct" || name.starts_with("offset")
}

fn short_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

fn methods_by_name(world: &World<'_>) -> BTreeMap<Box<str>, Vec<FunctionRef>> {
    let mut methods: BTreeMap<Box<str>, Vec<FunctionRef>> = BTreeMap::new();
    for (function, name) in world.methods() {
        methods.entry(name.into()).or_default().push(function);
    }
    methods
}

/// The instruction that names the callee of the call a step at `pc` makes:
/// one word can also stand for the moves in front of it.
pub(super) fn names_callee(f: &Function, pc: u32) -> u32 {
    let is_name = |op: &I| {
        matches!(
            op,
            I::InitCall { .. }
                | I::InitMethodCall { .. }
                | I::CallMethod { .. }
                | I::InitStaticCall { .. }
                | I::New { .. }
        )
    };
    let ahead = f.instructions.iter().skip(pc as usize);
    pc + ahead.take_while(|op| !is_name(op)).count() as u32
}

/// The calls of a function that no lowering looked at: `seen` are the
/// instructions of those it did. Nobody knows what they send.
pub(super) fn unseen(world: &World<'_>, function: FunctionRef, seen: &BTreeSet<u32>) -> Vec<Sent> {
    let Some((unit, f)) = world.function(function) else {
        return Vec::new();
    };
    let home = world.source(function).unit.0 as usize;
    let symbol = |id: SymbolId| Some(unit.symbols.get(id.index())?.name.to_ascii_lowercase());
    let method = |name: String| Reached::Method(name.into());
    let named = |id: phera_bytecode::NameId| {
        let name = unit.names.get(id.index())?;
        Some(method(name.to_ascii_lowercase()))
    };
    // Behind `CallMethod` the same call follows once more, step by step.
    let mut repeated = 0;
    let once = |&(pc, op): &(u32, &I)| {
        if pc < repeated {
            return false;
        }
        if let I::CallMethod { site, .. } = *op {
            repeated = f
                .method_sites
                .get(site.index())
                .map_or(0, |site| site.after.0);
        }
        true
    };
    (0..)
        .zip(&f.instructions)
        .filter(once)
        .filter(|(pc, _)| !seen.contains(pc))
        .filter_map(|(pc, op)| {
            let callee = match *op {
                I::InitCall { function } => match world.callee(home, function) {
                    Callee::Php { function, .. } => Reached::Function(function),
                    _ => return None,
                },
                I::InitMethodCall { method, .. } => named(method)?,
                I::CallMethod { site, .. } => named(f.method_sites.get(site.index())?.method)?,
                I::InitStaticCall { method: name, .. } => method(symbol(name)?),
                I::New { class } => {
                    let class = world.named_class(&symbol(class)?)?;
                    let own = world.method(class, "__construct", Some(class))?;
                    Reached::Function(own.0)
                }
                _ => return None,
            };
            Some(Sent {
                pc,
                callee,
                args: None,
            })
        })
        .collect()
}
