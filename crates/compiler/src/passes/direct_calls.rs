//! Calls to a function this file declares at its top level become one
//! `CallDirect` instead of `InitCall`, one `Send` per argument and `Call`.
//!
//! ```php
//! function add($a, $b) { return $a + $b; }
//! echo add($x, 2);
//! ```
//!
//! `add` is declared before the file's first line runs and can never be
//! declared again, so the call needs no lookup and the "undefined function"
//! check that `InitCall` makes before the arguments is never needed. Each
//! argument is put where `Send` would have read it, into one register of a
//! small argument area after the function's own registers:
//!
//! ```text
//! before                              after
//! InitCall add                        Nop
//! Move r5, $x ; SendValue r5          Move r5, $x ; Move r9, r5
//! LoadInt r6, 2 ; SendValue r6        LoadInt r6, 2 ; Move r10, r6
//! Call r7                             CallDirect add, args r9, count 2, r7
//! ```
//!
//! A call written inside another call's arguments uses the next area, so
//! `add(1, add(2, 3))` keeps the outer call's first argument while the inner
//! call runs. An argument with a name goes to the register of its parameter:
//! `in_array($id, $ids, strict: true)` and `add(b: 2, a: $x)` are calls like
//! any other (see [`places`]). Calls with spread arguments, more arguments
//! than parameters, a variadic or by-reference parameter keep the general
//! sequence, except that a native function's by-reference parameter may
//! receive a variable: `preg_match($pattern, $subject, $matches)` makes
//! `$matches` a reference into the area (`MakeReference`), as the general
//! `SendLocal` would at the same point.

use std::collections::HashMap;

use phera_bytecode::{
    ConstId, Constant, FetchMode, Function, FunctionId, Instruction, NameId, Path, PathBase,
    PathId, Reg, Symbol, SymbolId,
};

use super::optimize::BlockBoundaries;

/// What the pass needs to know about a function the file declares at its
/// top level.
pub(crate) struct DirectCallee {
    pub(crate) function: FunctionId,
    /// The names of its parameters.
    pub(crate) parameters: Vec<String>,
    /// A variadic or by-reference parameter: arguments need the general path.
    pub(crate) needs_general_call: bool,
}

/// The top-level functions of a file, by lowercased name.
pub(crate) type DirectCallees = HashMap<String, DirectCallee>;

/// A call whose arguments are being scanned.
struct OpenCall<'a> {
    callee: Option<DirectTarget<'a>>,
    init: usize,
    /// How many enclosing calls to top-level functions are open.
    level: usize,
    sends: Vec<usize>,
    /// The `NameArgument`s, each just before the send it names.
    names: Vec<(usize, NameId)>,
    /// A spread argument was seen.
    general: bool,
}

/// A call that will become `CallDirect`.
struct DirectCall<'a> {
    callee: DirectTarget<'a>,
    init: usize,
    level: usize,
    /// Each `Send`, with the position of its parameter.
    sends: Vec<(usize, usize)>,
    /// How many registers of the area the arguments fill.
    count: usize,
    call: usize,
    names: Vec<(usize, NameId)>,
    /// The parameters that named arguments skip, with their default values.
    skipped: Vec<(usize, Constant)>,
}

/// What the file calls, and the functions it can reach directly.
pub(crate) struct Names<'a> {
    pub(crate) symbols: &'a [Symbol],
    pub(crate) names: &'a [String],
    pub(crate) callees: &'a DirectCallees,
    pub(crate) native_functions: Option<&'a crate::NativeFunctions<'a>>,
}

#[derive(Clone, Copy)]
enum DirectTarget<'a> {
    Php(&'a DirectCallee),
    Native {
        symbol: SymbolId,
        positional: usize,
        /// Bit `n`: parameter `n` takes a reference (see
        /// [`crate::NativeFunction::Direct`]).
        by_reference: u64,
    },
}

/// Rewrite the eligible calls of one function. Returns where the argument
/// areas start, or `None` when nothing was rewritten.
pub(crate) fn rewrite(
    function: &mut Function,
    known: &Names<'_>,
    constants: &mut Vec<Constant>,
) -> Option<usize> {
    let calls = find_direct_calls(function, known);
    if calls.is_empty() {
        return None;
    }
    let boundaries = BlockBoundaries::new(function);
    // Lowering reserves one last slot for reference binding and the slow
    // comparison branch. When neither can run, the first argument window
    // can start in that slot. A truthiness jump can still fuse with its
    // producer into a comparison branch in the next pass.
    let uses_scratch = function.instructions.iter().any(|op| {
        matches!(
            op,
            Instruction::BindReference { .. }
                | Instruction::BinaryBranch { .. }
                | Instruction::BinaryBranchIf { .. }
                | Instruction::JumpIf { .. }
                | Instruction::JumpIfNot { .. }
        )
    });
    let first = usize::from(function.registers)
        - usize::from(!uses_scratch && function.handlers.is_empty());
    let mut areas = Vec::new();
    for call in &calls {
        if direct_local_copy(function, call, &boundaries).is_some() {
            continue;
        }
        if areas.len() <= call.level {
            areas.resize(call.level + 1, 0);
        }
        areas[call.level] = areas[call.level].max(call.count);
    }
    let starts: Vec<usize> = areas
        .iter()
        .scan(first, |next, size| {
            let start = *next;
            *next += size;
            Some(start)
        })
        .collect();
    let end = first + areas.iter().sum::<usize>();
    let registers = u16::try_from(end).ok()?;
    function.registers = registers;
    for call in calls {
        let area = starts.get(call.level).copied().unwrap_or(first);
        rewrite_call(function, &call, area, &boundaries, constants);
    }
    if end > first {
        for handler in &mut function.handlers {
            handler
                .cleanup
                .extend((first..end).map(|index| Reg(index as u16)));
        }
    }
    Some(first)
}

/// Where an argument was computed into a temporary just before being copied
/// into the argument area, compute it into the area instead:
/// `BinaryInt r5 = $n - 1; Move r9, r5` becomes `BinaryInt r9 = $n - 1`.
/// Returns whether anything changed, leaving `Nop`s behind.
pub(crate) fn write_arguments_in_place(
    function: &mut Function,
    area: usize,
    constants: &[Constant],
) -> bool {
    let mut changed = false;
    let targets = BlockBoundaries::jumps(function);
    for index in 1..function.instructions.len() {
        let Instruction::Move { dst, src } = function.instructions[index] else {
            continue;
        };
        if dst.index() < area
            || src.index() < function.locals.len()
            || src.index() >= area
            || targets.contains(index)
        {
            continue;
        }
        // The private temporary of a string or boolean literal cannot own
        // a reference or run a destructor. As for computed strings, a later
        // cast only blocks this fold when it actually reads the temporary.
        let literal = match function.instructions[index - 1] {
            Instruction::LoadConst { dst, constant } if dst == src => {
                matches!(
                    constants.get(constant.index()),
                    Some(Constant::String(_) | Constant::Bool(_))
                )
            }
            Instruction::LoadBool { dst, .. } => dst == src,
            _ => false,
        };
        let dead = if literal {
            super::integer_operands::string_dead_after(function, index, src)
        } else {
            super::integer_operands::dead_after(function, index, src)
        };
        if !dead {
            continue;
        }
        match concatenation(function, index, (src, dst), &targets) {
            Concatenation::Movable { start } => {
                for step in &mut function.instructions[start..index] {
                    write_concat_to(step, src, dst);
                }
                function.instructions[index] = Instruction::Nop;
                changed = true;
                continue;
            }
            Concatenation::Fixed => continue,
            Concatenation::None => {}
        }
        if let Some(producer) = retarget(function.instructions[index - 1], src, dst) {
            function.instructions[index - 1] = producer;
            function.instructions[index] = Instruction::Nop;
            changed = true;
        }
    }
    changed
}

/// The instructions that build the string which `Move to, from` copies.
enum Concatenation {
    /// Fewer than two concatenations.
    None,
    /// Those from `start` on can build it in `to`.
    Movable { start: usize },
    /// Something else between them needs `from` or can be jumped to.
    Fixed,
}

/// Every concatenation but the first appends to the string in its register.
/// Writing only the last one somewhere else would make it copy that string,
/// so all of them move or none does:
///
/// ```text
/// LoadConst r8, '/^'           LoadConst r12, '/^'
/// Concat r8, r8, r9            Concat r12, r12, r9
/// Concat r8, r8, r10           Concat r12, r12, r10
/// Move r12, r8                 Nop
/// ```
fn concatenation(
    function: &Function,
    end: usize,
    (from, to): (Reg, Reg),
    targets: &BlockBoundaries,
) -> Concatenation {
    use Instruction as I;
    use phera_bytecode::BinaryOp::Concat;
    let mut concatenations = 0;
    let mut start = None;
    for index in (0..end).rev() {
        let instruction = function.instructions[index];
        match instruction {
            I::Binary {
                op: Concat,
                dst,
                lhs,
                rhs,
            } if dst == from && rhs != from => {
                concatenations += 1;
                if lhs != from {
                    start = Some(index);
                    break;
                }
            }
            I::LoadConst { dst, .. } if dst == from => {
                start = Some(index);
                break;
            }
            _ => {
                let touched = std::cell::Cell::new(false);
                let touch = |register| {
                    if register == from || register == to {
                        touched.set(true);
                    }
                };
                if !super::operand_regs::visit(function, instruction, touch, touch) || touched.get()
                {
                    break;
                }
            }
        }
        if targets.contains(index) {
            break;
        }
    }
    match (concatenations, start) {
        (0 | 1, _) => Concatenation::None,
        (_, Some(start)) => Concatenation::Movable { start },
        (_, None) => Concatenation::Fixed,
    }
}

/// Makes a step of a [`Concatenation`] work on `to` instead of `from`.
fn write_concat_to(instruction: &mut Instruction, from: Reg, to: Reg) {
    match instruction {
        Instruction::LoadConst { dst, .. } if *dst == from => *dst = to,
        Instruction::Binary { dst, lhs, .. } if *dst == from => {
            *dst = to;
            if *lhs == from {
                *lhs = to;
            }
        }
        _ => {}
    }
}

/// The same instruction writing `to` instead of `from`, for instructions
/// whose only effect on registers is writing their destination.
fn retarget(instruction: Instruction, from: Reg, to: Reg) -> Option<Instruction> {
    use Instruction as I;
    let retargeted = match instruction {
        I::LoadInt { dst, value } if dst == from => I::LoadInt { dst: to, value },
        I::LoadConst { dst, constant } if dst == from => I::LoadConst { dst: to, constant },
        I::FetchConstant { dst, constant } if dst == from => I::FetchConstant { dst: to, constant },
        I::LoadNull { dst } if dst == from => I::LoadNull { dst: to },
        I::LoadBool { dst, value } if dst == from => I::LoadBool { dst: to, value },
        I::Move { dst, src } if dst == from => I::Move { dst: to, src },
        I::Binary { op, dst, lhs, rhs } if dst == from => I::Binary {
            op,
            dst: to,
            lhs,
            rhs,
        },
        I::BinaryInt { op, dst, lhs, rhs } if dst == from => I::BinaryInt {
            op,
            dst: to,
            lhs,
            rhs,
        },
        I::Call { dst, result } if dst == from => I::Call { dst: to, result },
        I::CallDirect {
            function,
            args,
            count,
            dst,
            result,
            by_copy,
        } if dst == from => I::CallDirect {
            function,
            args,
            count,
            dst: to,
            result,
            by_copy,
        },
        I::CallNativeDirect {
            function,
            args,
            count,
            dst,
            result,
        } if dst == from => I::CallNativeDirect {
            function,
            args,
            count,
            dst: to,
            result,
        },
        _ => return None,
    };
    Some(retargeted)
}

/// Scan the function once, matching every call start with its `Send`s and
/// its `Call`.
fn find_direct_calls<'a>(function: &Function, known: &Names<'a>) -> Vec<DirectCall<'a>> {
    let mut open: Vec<OpenCall> = Vec::new();
    let mut found = Vec::new();
    for (index, instruction) in function.instructions.iter().enumerate() {
        match instruction {
            Instruction::InitCall { function } => {
                let callee = known.symbols.get(function.index()).and_then(|symbol| {
                    if let Some(callee) = known.callees.get(&symbol.name) {
                        return Some(DirectTarget::Php(callee));
                    }
                    if symbol.fallback.is_some() {
                        return None;
                    }
                    match (known.native_functions?.lookup)(&symbol.name)? {
                        crate::NativeFunction::Direct {
                            positional,
                            by_reference,
                        } => Some(DirectTarget::Native {
                            symbol: *function,
                            positional,
                            by_reference,
                        }),
                        crate::NativeFunction::General => None,
                    }
                });
                open.push(open_call(&open, callee, index));
            }
            Instruction::InitDynamicCall { .. }
            | Instruction::InitUserCallback { .. }
            | Instruction::InitMethodCall { .. }
            | Instruction::InitStaticCall { .. }
            | Instruction::DynamicMethodCall { .. }
            | Instruction::StaticCall { .. }
            | Instruction::New { .. }
            | Instruction::NewDynamic { .. } => open.push(open_call(&open, None, index)),
            Instruction::SendValue { .. }
            | Instruction::SendLocal { .. }
            | Instruction::SendPath { .. } => {
                if let Some(call) = open.last_mut() {
                    call.sends.push(index);
                }
            }
            Instruction::NameArgument { name } => {
                if let Some(call) = open.last_mut() {
                    call.names.push((index, *name));
                }
            }
            Instruction::SendSpread { .. } | Instruction::SendUserCallback { .. } => {
                if let Some(call) = open.last_mut() {
                    call.general = true;
                }
            }
            Instruction::Call { .. } => {
                if let Some(call) = open
                    .pop()
                    .and_then(|call| direct_call(function, known, call, index))
                {
                    found.push(call);
                }
            }
            Instruction::MakeCallable { .. } => {
                open.pop();
            }
            _ => {}
        }
    }
    found
}

/// Start tracking a call; its argument area is one deeper than the
/// enclosing direct call's.
fn open_call<'a>(
    open: &[OpenCall<'a>],
    callee: Option<DirectTarget<'a>>,
    init: usize,
) -> OpenCall<'a> {
    OpenCall {
        callee,
        init,
        level: open.iter().filter(|call| call.callee.is_some()).count(),
        sends: Vec::new(),
        names: Vec::new(),
        general: false,
    }
}

/// The finished call, if it can be a `CallDirect`. A native function's
/// by-reference parameter must receive a variable (`SendLocal`); anything
/// else there (a property, an element, a value) keeps the general call.
fn direct_call<'a>(
    function: &Function,
    known: &Names<'_>,
    call: OpenCall<'a>,
    index: usize,
) -> Option<DirectCall<'a>> {
    let callee = call.callee?;
    if call.general {
        return None;
    }
    let (sends, skipped) = places(&call, callee, known)?;
    let count = sends.len() + skipped.len();
    let fits = match callee {
        DirectTarget::Php(callee) => !callee.needs_general_call && count <= callee.parameters.len(),
        DirectTarget::Native {
            positional,
            by_reference,
            ..
        } => {
            count <= positional
                && sends.iter().all(|&(send, position)| {
                    by_reference & (1 << position) == 0
                        || matches!(function.instructions[send], Instruction::SendLocal { .. })
                })
        }
    };
    fits.then_some(DirectCall {
        callee,
        init: call.init,
        level: call.level,
        sends,
        count,
        call: index,
        names: call.names,
        skipped,
    })
}

/// Each `Send` with the position of its parameter.
type Sends = Vec<(usize, usize)>;

/// The parameter each argument is for, and the default values of the
/// parameters that names skip.
///
/// ```php
/// in_array($id, $ids, strict: true);                // 0, 1, 2
/// add(b: 2, a: $x);                                 // 1, 0
/// json_decode($json, flags: JSON_THROW_ON_ERROR);   // 0, 3; skips 1 and 2
/// ```
///
/// PHP gives a built-in function the default values as arguments. A function
/// written in PHP can see which arguments were left out, so a call that skips
/// one of its parameters is not for here, nor is one that names an unknown
/// parameter, one twice, or skips one without a default.
fn places(
    call: &OpenCall<'_>,
    callee: DirectTarget<'_>,
    known: &Names<'_>,
) -> Option<(Sends, Vec<(usize, Constant)>)> {
    let positional = call.sends.len().checked_sub(call.names.len())?;
    let mut sends: Sends = call.sends[..positional]
        .iter()
        .enumerate()
        .map(|(position, &send)| (send, position))
        .collect();
    if call.names.is_empty() {
        return Some((sends, Vec::new()));
    }
    let natives = match callee {
        DirectTarget::Php(_) => Vec::new(),
        DirectTarget::Native { symbol, .. } => {
            (known.native_functions?.parameters)(&known.symbols.get(symbol.index())?.name)
        }
    };
    // Bit `n`: parameter `n` has its argument.
    let mut filled = match positional {
        0..64 => (1u64 << positional) - 1,
        _ => return None,
    };
    for (&send, &(named, name)) in call.sends[positional..].iter().zip(&call.names) {
        let name = known.names.get(name.index())?;
        let position = match callee {
            DirectTarget::Php(callee) => callee.parameters.iter().position(|known| known == name),
            DirectTarget::Native { .. } => natives.iter().position(|known| known.name == name),
        }?;
        if named + 1 != send || position >= 64 || filled & (1 << position) != 0 {
            return None;
        }
        filled |= 1 << position;
        sends.push((send, position));
    }
    let count = 64 - filled.leading_zeros() as usize;
    let skipped = (0..count)
        .filter(|position| filled & (1 << position) == 0)
        .map(|position| Some((position, natives.get(position)?.default.clone()?)))
        .collect::<Option<Vec<_>>>()?;
    // Each is loaded where a name or the start of the call was.
    (skipped.len() <= call.names.len() + 1).then_some((sends, skipped))
}

/// A 1-argument PHP direct call whose sole send is `SendLocal` immediately
/// before `Call` (with no jump landing on `Call`): `CallDirect` reads the local
/// by copy directly, skipping the intermediate `Move` into an argument area.
fn direct_local_copy(
    function: &Function,
    call: &DirectCall,
    boundaries: &BlockBoundaries,
) -> Option<Reg> {
    let DirectTarget::Php(_) = call.callee else {
        return None;
    };
    let &[(send, 0)] = call.sends.as_slice() else {
        return None;
    };
    if send + 1 != call.call || boundaries.contains(call.call) {
        return None;
    }
    match function.instructions[send] {
        Instruction::SendLocal { local } => Some(local),
        _ => None,
    }
}

/// Replace one call's instructions: the start disappears, each `Send`
/// copies its argument into the area (or a single local is passed directly by
/// copy), and `Call` becomes `CallDirect`.
fn rewrite_call(
    function: &mut Function,
    call: &DirectCall,
    area: usize,
    boundaries: &BlockBoundaries,
    constants: &mut Vec<Constant>,
) {
    let unused = call.names.iter().map(|&(index, _)| index);
    for index in unused.clone().chain([call.init]) {
        function.instructions[index] = Instruction::Nop;
    }
    for (index, (position, value)) in unused.chain([call.init]).zip(&call.skipped) {
        let dst = Reg((area + position) as u16);
        function.instructions[index] = load(dst, value, constants);
    }
    if let Some(local) = direct_local_copy(function, call, boundaries)
        && let DirectTarget::Php(callee) = call.callee
        && let Instruction::Call { dst, result } = function.instructions[call.call]
    {
        function.instructions[call.sends[0].0] = Instruction::Nop;
        function.instructions[call.call] = Instruction::CallDirect {
            function: callee.function,
            args: local,
            count: 1,
            dst,
            result,
            by_copy: true,
        };
        return;
    }
    let by_reference = match call.callee {
        DirectTarget::Native { by_reference, .. } => by_reference,
        DirectTarget::Php(_) => 0,
    };
    for &(send, position) in &call.sends {
        let dst = Reg((area + position) as u16);
        function.instructions[send] = match function.instructions[send] {
            Instruction::SendValue { src, .. } => Instruction::Move { dst, src },
            // The variable becomes a reference, which the argument shares.
            Instruction::SendLocal { local } if by_reference & (1 << position) != 0 => {
                let path = PathId(function.paths.len() as u32);
                function.paths.push(Path {
                    base: PathBase::Register(local),
                    steps: Vec::new(),
                });
                Instruction::MakeReference { dst, path }
            }
            Instruction::SendLocal { local } => Instruction::Move { dst, src: local },
            Instruction::SendPath { path } => Instruction::Fetch {
                dst,
                path,
                mode: FetchMode::Read,
            },
            other => other,
        };
    }
    if let Instruction::Call { dst, result } = function.instructions[call.call] {
        let args = Reg(area as u16);
        let count = call.count as u16;
        function.instructions[call.call] = match call.callee {
            DirectTarget::Php(callee) => Instruction::CallDirect {
                function: callee.function,
                args,
                count,
                dst,
                result,
                by_copy: false,
            },
            DirectTarget::Native { symbol, .. } => Instruction::CallNativeDirect {
                function: symbol,
                args,
                count,
                dst,
                result,
            },
        };
    }
}

/// The instruction that puts a parameter's default value into `dst`.
fn load(dst: Reg, value: &Constant, constants: &mut Vec<Constant>) -> Instruction {
    match *value {
        Constant::Null => Instruction::LoadNull { dst },
        Constant::Bool(value) => Instruction::LoadBool { dst, value },
        Constant::Int(value) if let Ok(value) = i32::try_from(value) => {
            Instruction::LoadInt { dst, value }
        }
        ref value => {
            constants.push(value.clone());
            Instruction::LoadConst {
                dst,
                constant: ConstId(constants.len() as u32 - 1),
            }
        }
    }
}

#[test]
fn literal_argument_stays_in_its_temporary_when_a_later_cast_reads_it() {
    use phera_bytecode::{CastKind, Instruction as I, Target};
    let mut function = Function {
        instructions: vec![
            I::LoadConst {
                dst: Reg(0),
                constant: ConstId(0),
            },
            I::Move {
                dst: Reg(2),
                src: Reg(0),
            },
            I::JumpIf {
                condition: Reg(2),
                target: Target(4),
            },
            I::ReturnNull,
            I::Cast {
                dst: Reg(1),
                src: Reg(0),
                to: CastKind::Bool,
            },
            I::Return { src: Reg(1) },
        ]
        .into(),
        registers: 3,
        lines: vec![1; 6],
        ..Function::default()
    };
    let constants = [Constant::String(b"/".to_vec())];
    assert!(!write_arguments_in_place(&mut function, 2, &constants));
    assert!(matches!(function.instructions[1], I::Move { .. }));
}
