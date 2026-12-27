//! Calls by name that Tier 2 binds when it compiles their caller.
//!
//! ```php
//! // lib.php                          // main.php
//! function area($w, $h = 1) { … }     for (…) $sum += area($i, 3);
//!                                     for (…) $sum += area(h: 3, w: $i);
//! ```
//!
//! The compiler knows the functions of one file, and calls those by number
//! (`CallDirect`). The name of any other is looked up when the program runs.
//! A declared function stays, so once there is one, the call is the same as
//! that of a function of the file: one [`Op::CallFast`]. Its arguments are
//! put in the order of the parameters here, once, instead of at every call.
//!
//! [`Op::CallFast`]: crate::fast_tier::Op::CallFast

use phera_bytecode::{CompiledUnit, Constant, Function, Instruction as I, Reg, SymbolId};
use smallvec::SmallVec;

use crate::calls::fast_named_calls::named_target_at;
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::fast_tier::MAX_ARGUMENTS;
use crate::unit_caches::NamedTarget;

/// For how long the names mean what Tier 2 bound them to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BoundNames {
    /// It bound none.
    #[default]
    None,
    /// As long as the functions of the program stay declared.
    Declared,
    /// For this request: a call of `helper()` in a namespace has bound the
    /// global function, and the next request may declare the other first.
    Request,
}

/// A call by name whose function is known.
pub(super) struct NamedCall {
    /// The bytecode IPs of its `InitCall` and after its `Call`.
    pub(super) init: usize,
    pub(super) end: usize,
    pub(super) callee: FunctionIndex,
    /// How many of the callee's parameters, from the first on, get a value.
    pub(super) count: usize,
    /// The parameter of each argument, in the order of the call.
    pub(super) positions: SmallVec<[u8; 4]>,
    /// Those between them that the call leaves out, with the instruction of
    /// the callee that loads the default value.
    pub(super) defaults: SmallVec<[(u8, I); 2]>,
    /// The first of the registers that already have the arguments side by
    /// side, and whether they stay there.
    pub(super) in_place: Option<(Reg, bool)>,
    pub(super) bound: BoundNames,
}

/// The call that starts at `init`.
pub(super) fn starting_at(calls: &[NamedCall], init: usize) -> Option<&NamedCall> {
    let at = calls.binary_search_by_key(&init, |call| call.init).ok()?;
    Some(&calls[at])
}

/// The calls by name in `function`, which is number `caller`, that Tier 2
/// makes. `end_of` finds the end of a call whose arguments it can work out;
/// `room` is how many registers there are above the frame.
pub(super) fn bind(
    code: &CodeTable,
    caller: FunctionIndex,
    function: &Function,
    room: usize,
    end_of: impl Fn(usize) -> Option<usize>,
) -> Vec<NamedCall> {
    let instructions = &function.instructions;
    instructions
        .iter()
        .enumerate()
        .filter_map(|(init, instruction)| {
            let I::InitCall { function: symbol } = *instruction else {
                return None;
            };
            let (callee, bound) = declared(code, caller, init, symbol)?;
            let span = (init, end_of(init)?);
            bind_call(code, (caller, instructions), span, (callee, bound))
                .filter(|call| call.count <= room)
        })
        .collect()
}

/// The PHP function that the `InitCall` at `init` of `caller` calls, now and
/// from now on.
fn declared(
    code: &CodeTable,
    caller: FunctionIndex,
    init: usize,
    symbol: SymbolId,
) -> Option<(FunctionIndex, BoundNames)> {
    let name = code.unit(caller).symbols.get(symbol.index())?;
    let own = code.names.get(name.name.as_bytes());
    if name.fallback.is_none() {
        return Some((own?, BoundNames::Declared));
    }
    // The first call from this place decides for all that follow.
    match named_target_at(code, caller, init + 1, symbol) {
        NamedTarget::Php(function) if own != Some(function) => {
            Some((function, BoundNames::Request))
        }
        NamedTarget::Php(_) | NamedTarget::Unknown => Some((own?, BoundNames::Declared)),
        NamedTarget::Native(..)
        | NamedTarget::Class(_)
        | NamedTarget::Other
        | NamedTarget::Diverged => None,
    }
}

fn bind_call(
    code: &CodeTable,
    (caller, instructions): (FunctionIndex, &[I]),
    (init, end): (usize, usize),
    (callee, bound): (FunctionIndex, BoundNames),
) -> Option<NamedCall> {
    let facts = code.facts(callee);
    if facts.shape() != FunctionShape::Plain || !facts.takes_values_only() {
        return None;
    }
    let body = code.function(callee);
    let mut positions = SmallVec::<[u8; 4]>::new();
    let mut sources = SmallVec::<[Option<(Reg, bool)>; 4]>::new();
    let mut passed = 0u32;
    let mut named = None;
    for &instruction in &instructions[init + 1..end - 1] {
        let source = match instruction {
            I::NameArgument { name } => {
                let key = code.unit_prop_key(caller, name);
                let is_named = |parameter: &phera_bytecode::Parameter| {
                    code.unit_prop_key(callee, parameter.name) == key
                };
                named = Some(body.parameters.iter().position(is_named)?);
                continue;
            }
            I::SendLocal { local: src } | I::SendValue { src, .. } => Some((src, true)),
            I::SendTake { src, .. } => Some((src, false)),
            I::SendConst { .. } | I::SendPath { .. } => None,
            _ => continue,
        };
        let position = named.take().unwrap_or(positions.len());
        if position >= body.parameters.len().min(MAX_ARGUMENTS) || passed >> position & 1 != 0 {
            return None;
        }
        passed |= 1 << position;
        positions.push(position as u8);
        sources.push(source);
    }

    let count = (u32::BITS - passed.leading_zeros()) as usize;
    if count < facts.required as usize {
        return None;
    }
    let mut defaults = SmallVec::new();
    for position in (0..count).filter(|position| passed >> position & 1 == 0) {
        defaults.push((
            position as u8,
            literal_default(code.unit(callee), body, position)?,
        ));
    }
    Some(NamedCall {
        init,
        end,
        callee,
        count,
        in_place: side_by_side(&instructions[init + 1..end - 1], &positions, &sources),
        positions,
        defaults,
        bound,
    })
}

/// The instruction that gives parameter `position` of `body` its default
/// value, when that is a literal:
///
/// ```php
/// function page($items, $size = 20, $url = BASE) {}   // $size
/// ```
fn literal_default(unit: &CompiledUnit, body: &Function, position: usize) -> Option<I> {
    let at = body.instructions.iter().position(
        |instruction| matches!(instruction, I::ReceiveDefault { param, .. } if param.index() == position),
    )?;
    let I::ReceiveDefault { passed, .. } = body.instructions[at] else {
        return None;
    };
    let load = *body.instructions.get(at + 1)?;
    // A text or an array is a literal of the callee's file, which the caller
    // has no number for.
    if let I::LoadConst { constant, .. } = load
        && !match unit.constants.get(constant.index())? {
            Constant::Null | Constant::Bool(_) | Constant::Float(_) => true,
            Constant::Array(array) => array.is_empty(),
            _ => false,
        }
    {
        return None;
    }
    let dst = match load {
        I::LoadInt { dst, .. }
        | I::LoadBool { dst, .. }
        | I::LoadNull { dst }
        | I::LoadConst { dst, .. } => dst,
        _ => return None,
    };
    (dst.index() == position && passed.index() == at + 2).then_some(load)
}

/// [`NamedCall::in_place`]: for `f($i)` and `f($i + 1, $n * 2)`.
fn side_by_side(
    instructions: &[I],
    positions: &[u8],
    sources: &[Option<(Reg, bool)>],
) -> Option<(Reg, bool)> {
    let Some(&first) = sources.first() else {
        return Some((Reg(0), true));
    };
    let (first, stays) = first?;
    let in_order = positions
        .iter()
        .zip(sources)
        .enumerate()
        .all(|(index, (&position, source))| {
            position as usize == index && *source == Some((Reg(first.0 + index as u16), stays))
        });
    // A register that another argument needs again after its send.
    let sent_at = |instruction: &I| match *instruction {
        I::SendLocal { local: src } | I::SendValue { src, .. } | I::SendTake { src, .. } => {
            Some(src)
        }
        _ => None,
    };
    let stable = instructions.iter().enumerate().all(|(at, instruction)| {
        sent_at(instruction)
            .is_none_or(|src| !super::lower::written(instructions, at + 1..instructions.len(), src))
    });
    (in_order && stable).then_some((first, stays))
}
