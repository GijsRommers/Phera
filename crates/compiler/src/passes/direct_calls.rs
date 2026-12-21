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
//! call runs. Calls with named or spread arguments, more arguments than
//! parameters, a variadic or by-reference parameter keep the general
//! sequence, except that a native function's by-reference parameter may
//! receive a variable: `preg_match($pattern, $subject, $matches)` makes
//! `$matches` a reference into the area (`MakeReference`), as the general
//! `SendLocal` would at the same point.

use std::collections::HashMap;

use phera_bytecode::{
    FetchMode, Function, FunctionId, Instruction, Path, PathBase, PathId, Reg, Symbol, SymbolId,
};

/// What the pass needs to know about a function the file declares at its
/// top level.
#[derive(Clone, Copy)]
pub(crate) struct DirectCallee {
    pub(crate) function: FunctionId,
    pub(crate) parameters: usize,
    /// A variadic or by-reference parameter: arguments need the general path.
    pub(crate) needs_general_call: bool,
}

/// The top-level functions of a file, by lowercased name.
pub(crate) type DirectCallees = HashMap<String, DirectCallee>;

/// A call whose arguments are being scanned.
struct OpenCall {
    callee: Option<DirectTarget>,
    init: usize,
    /// How many enclosing calls to top-level functions are open.
    level: usize,
    sends: Vec<usize>,
    /// A named or spread argument was seen.
    general: bool,
}

/// A call that will become `CallDirect`.
struct DirectCall {
    callee: DirectTarget,
    init: usize,
    level: usize,
    sends: Vec<usize>,
    call: usize,
}

#[derive(Clone, Copy)]
enum DirectTarget {
    Php(DirectCallee),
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
    symbols: &[Symbol],
    callees: &DirectCallees,
    native_functions: Option<&crate::NativeFunctions<'_>>,
) -> Option<usize> {
    let calls = find_direct_calls(function, symbols, callees, native_functions);
    if calls.is_empty() {
        return None;
    }
    let boundaries = crate::passes::optimize::block_boundaries(function);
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
        areas[call.level] = areas[call.level].max(call.sends.len());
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
        rewrite_call(function, &call, area, &boundaries);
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
pub(crate) fn write_arguments_in_place(function: &mut Function, area: usize) -> bool {
    let mut changed = false;
    let targets: std::collections::HashSet<_> = function
        .instructions
        .iter()
        .filter_map(crate::passes::optimize::target)
        .map(|target| target.index())
        .collect();
    for index in 1..function.instructions.len() {
        let Instruction::Move { dst, src } = function.instructions[index] else {
            continue;
        };
        if dst.index() < area
            || src.index() < function.locals.len()
            || src.index() >= area
            || targets.contains(&index)
            || !crate::passes::integer_operands::dead_after(function, index, src)
        {
            continue;
        }
        if let Some(producer) = retarget(function.instructions[index - 1], src, dst) {
            function.instructions[index - 1] = producer;
            function.instructions[index] = Instruction::Nop;
            changed = true;
        }
    }
    changed
}

/// The same instruction writing `to` instead of `from`, for instructions
/// whose only register write is their destination and which read every
/// operand before writing it.
fn retarget(instruction: Instruction, from: Reg, to: Reg) -> Option<Instruction> {
    use Instruction as I;
    let retargeted = match instruction {
        I::LoadInt { dst, value } if dst == from => I::LoadInt { dst: to, value },
        I::LoadConst { dst, constant } if dst == from => I::LoadConst { dst: to, constant },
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
        I::Unary { op, dst, src } if dst == from => I::Unary { op, dst: to, src },
        I::Cast { to: kind, dst, src } if dst == from => I::Cast {
            to: kind,
            dst: to,
            src,
        },
        I::BuiltinUnary { op, dst, src } if dst == from => I::BuiltinUnary { op, dst: to, src },
        I::NamespacedBuiltin { op, dst, src } if dst == from => {
            I::NamespacedBuiltin { op, dst: to, src }
        }
        I::NewArray { dst, capacity } if dst == from => I::NewArray { dst: to, capacity },
        I::BuiltinFrame { op, dst } if dst == from => I::BuiltinFrame { op, dst: to },
        I::FetchClassName { dst, class } if dst == from => I::FetchClassName { dst: to, class },
        I::FetchConstant { dst, constant } if dst == from => I::FetchConstant { dst: to, constant },
        I::FetchNamedClassConstant { dst, class, name } if dst == from => {
            I::FetchNamedClassConstant {
                dst: to,
                class,
                name,
            }
        }
        I::FetchThis { dst } if dst == from => I::FetchThis { dst: to },
        I::ThisOrNull { dst } if dst == from => I::ThisOrNull { dst: to },
        I::IssetLocal { dst, local } if dst == from => I::IssetLocal { dst: to, local },
        I::ArrayKeyExists { dst, key, array } if dst == from => I::ArrayKeyExists {
            dst: to,
            key,
            array,
        },
        I::InstanceOf { dst, src, class } if dst == from => I::InstanceOf {
            dst: to,
            src,
            class,
        },
        I::InLiteralArray {
            dst,
            needle,
            haystack,
            strict,
        } if dst == from => I::InLiteralArray {
            dst: to,
            needle,
            haystack,
            strict,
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
fn find_direct_calls(
    function: &Function,
    symbols: &[Symbol],
    callees: &DirectCallees,
    native_functions: Option<&crate::NativeFunctions<'_>>,
) -> Vec<DirectCall> {
    let mut open: Vec<OpenCall> = Vec::new();
    let mut found = Vec::new();
    for (index, instruction) in function.instructions.iter().enumerate() {
        match instruction {
            Instruction::InitCall { function } => {
                let callee = symbols.get(function.index()).and_then(|symbol| {
                    if let Some(callee) = callees.get(&symbol.name) {
                        return Some(DirectTarget::Php(*callee));
                    }
                    if symbol.fallback.is_some() {
                        return None;
                    }
                    match (native_functions?.lookup)(&symbol.name)? {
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
            Instruction::SendSpread { .. }
            | Instruction::NameArgument { .. }
            | Instruction::SendUserCallback { .. } => {
                if let Some(call) = open.last_mut() {
                    call.general = true;
                }
            }
            Instruction::Call { .. } => {
                if let Some(call) = open
                    .pop()
                    .and_then(|call| direct_call(function, call, index))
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
fn open_call(open: &[OpenCall], callee: Option<DirectTarget>, init: usize) -> OpenCall {
    OpenCall {
        callee,
        init,
        level: open.iter().filter(|call| call.callee.is_some()).count(),
        sends: Vec::new(),
        general: false,
    }
}

/// The finished call, if it can be a `CallDirect`. A native function's
/// by-reference parameter must receive a variable (`SendLocal`); anything
/// else there (a property, an element, a value) keeps the general call.
fn direct_call(function: &Function, call: OpenCall, index: usize) -> Option<DirectCall> {
    let callee = call.callee?;
    let count = call.sends.len();
    let fits = !call.general
        && match callee {
            DirectTarget::Php(callee) => !callee.needs_general_call && count <= callee.parameters,
            DirectTarget::Native {
                positional,
                by_reference,
                ..
            } => {
                count <= positional
                    && call.sends.iter().enumerate().all(|(position, &send)| {
                        by_reference & (1 << position) == 0
                            || matches!(function.instructions[send], Instruction::SendLocal { .. })
                    })
            }
        };
    fits.then_some(DirectCall {
        callee,
        init: call.init,
        level: call.level,
        sends: call.sends,
        call: index,
    })
}

/// A 1-argument PHP direct call whose sole send is `SendLocal` immediately
/// before `Call` (with no jump landing on `Call`): `CallDirect` reads the local
/// by copy directly, skipping the intermediate `Move` into an argument area.
fn direct_local_copy(
    function: &Function,
    call: &DirectCall,
    boundaries: &std::collections::HashSet<usize>,
) -> Option<Reg> {
    let DirectTarget::Php(_) = call.callee else {
        return None;
    };
    let [send] = call.sends.as_slice() else {
        return None;
    };
    if *send + 1 != call.call || boundaries.contains(&call.call) {
        return None;
    }
    match function.instructions[*send] {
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
    boundaries: &std::collections::HashSet<usize>,
) {
    function.instructions[call.init] = Instruction::Nop;
    if let Some(local) = direct_local_copy(function, call, boundaries)
        && let DirectTarget::Php(callee) = call.callee
        && let Instruction::Call { dst, result } = function.instructions[call.call]
    {
        function.instructions[call.sends[0]] = Instruction::Nop;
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
    for (position, &send) in call.sends.iter().enumerate() {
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
        let count = call.sends.len() as u16;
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
