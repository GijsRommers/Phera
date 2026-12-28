//! Which `foreach` loops by reference can have their array copied while they
//! run.
//!
//! PHP makes each element a reference when the loop gets to it, also in an
//! array that has other owners by then, so a copy taken inside the loop sees
//! what the loop writes later:
//!
//! ```php
//! foreach ($list as &$entry) {
//!     $copy ??= $list;
//!     $entry *= 10;        // also in $copy
//! }
//! ```
//!
//! A shared array does not change in Phera, so such a loop makes the elements
//! it still has to visit references before the array gets another owner. That
//! costs time and memory for elements that a `break` never gets to, and most
//! loops only use the element. This marks the ones that need it.
//!
//! A loop marked without need gives the same results, only slower. One that
//! misses its mark goes on in a copy of its own when the array was shared:
//! the copy then keeps the elements the loop had not reached.

use phera_bytecode::{Function, Instruction, IterId, Path, PathBase, Reg, Step, Symbol};

use super::operand_regs;

/// Sets `copied` of every `IterStartReference` whose loop needs it.
pub(crate) fn mark(
    function: &mut Function,
    symbols: &[Symbol],
    natives: Option<&crate::NativeFunctions<'_>>,
    reference_captures: &[Reg],
) {
    for start in 0..function.instructions.len() {
        let Instruction::IterStartReference { iter, path, .. } = function.instructions[start]
        else {
            continue;
        };
        let needed = match (
            function.paths.get(path.index()),
            body(function, start, iter),
        ) {
            (Some(subject), Some(body)) => {
                let others = reaches_other_code(function, subject, reference_captures);
                body.iter().any(|&instruction| {
                    copies(function, subject, instruction)
                        || others && runs_other_code(instruction, symbols, natives)
                })
            }
            _ => true,
        };
        if let Instruction::IterStartReference { copied, .. } = &mut function.instructions[start] {
            *copied = needed;
        }
    }
}

/// The instructions between the loop's `IterNext` and its end, in the order
/// of the source: nothing has moved yet.
fn body(function: &Function, start: usize, iterator: IterId) -> Option<&[Instruction]> {
    let (next, end) =
        function.instructions[start..]
            .iter()
            .enumerate()
            .find_map(|(offset, instruction)| match *instruction {
                Instruction::IterNext { iter, end, .. }
                | Instruction::IterNextKeyed { iter, end, .. }
                    if iter == iterator =>
                {
                    Some((start + offset, end.index()))
                }
                _ => None,
            })?;
    function.instructions.get(next + 1..end)
}

/// Whether code outside this function can read the variable the loop walks.
fn reaches_other_code(function: &Function, subject: &Path, reference_captures: &[Reg]) -> bool {
    let (PathBase::Register(local), []) = (subject.base, subject.steps.as_slice()) else {
        // A property, a static property, a global, or an element, which can
        // be one of an object.
        return true;
    };
    if function.dynamic_scope
        || reference_captures.contains(&local)
        || function
            .parameters
            .get(local.index())
            .is_some_and(|parameter| parameter.by_reference)
    {
        return true;
    }
    function
        .instructions
        .iter()
        .any(|instruction| match *instruction {
            Instruction::BindGlobal { local: bound, .. }
            | Instruction::BindStatic { local: bound, .. }
            // A by-reference parameter can keep it.
            | Instruction::SendLocal { local: bound } => bound == local,
            Instruction::Capture { src, .. } => src == local,
            Instruction::MakeReference { path, .. } | Instruction::BindReference { path, .. } => {
                function
                    .paths
                    .get(path.index())
                    .is_none_or(|path| is_whole(path, local))
            }
            _ => false,
        })
}

fn is_whole(path: &Path, local: Reg) -> bool {
    path.base == PathBase::Register(local) && path.steps.is_empty()
}

/// Whether `instruction` can give the array of `subject` another owner.
fn copies(function: &Function, subject: &Path, instruction: Instruction) -> bool {
    use Instruction as I;
    let path = operand_regs::path_operand(instruction).and_then(|path| {
        // An unknown path is no path of this function.
        function.paths.get(path.index())
    });
    // `$list['total']` and `count($list)` look at the array and let it go.
    let (PathBase::Register(local), []) = (subject.base, subject.steps.as_slice()) else {
        let reads = matches!(
            instruction,
            I::Fetch { .. }
                | I::FetchIndex { .. }
                | I::FetchProp { .. }
                | I::SendPath { .. }
                | I::MakeReference { .. }
        );
        return reads && path.is_none_or(|path| can_name_the_same(path, subject));
    };
    match instruction {
        I::BuiltinUnary { .. }
        | I::IssetLocal { .. }
        | I::JumpIf { .. }
        | I::JumpIfNot { .. }
        | I::JumpIfNull { .. }
        | I::JumpIfNotNull { .. }
        | I::ArrayKeyExists { .. }
        | I::FetchIndex { .. }
        // `$list = []` and `unset($list)` write to the register only.
        | I::Clear { .. }
        | I::ClearSet { .. }
        | I::UnsetLocal { .. } => return false,
        I::Include { .. } | I::Eval { .. } => return true,
        _ => {}
    }
    if let Some(path) = path {
        match (path.base, instruction) {
            (PathBase::Globals | PathBase::GlobalNamed { .. } | PathBase::Named(_), _) => {
                return true;
            }
            (_, I::Fetch { .. } | I::SendPath { .. } | I::MakeReference { .. })
                if is_whole(path, local) =>
            {
                return true;
            }
            _ => {}
        }
    }
    let mut reads = 0;
    let known = operand_regs::visit(
        function,
        instruction,
        |register| reads += usize::from(register == local),
        |_| {},
    );
    // The path is rooted in the variable, which is not a read of all of it.
    let rooted = path.is_some_and(|path| path.base == PathBase::Register(local));
    !known || reads > usize::from(rooted)
}

/// Whether `path` can be another way to write `subject`, as `$this->rows`
/// and `$report->rows` can.
fn can_name_the_same(path: &Path, subject: &Path) -> bool {
    match (path.steps.last(), subject.steps.last()) {
        (Some(Step::Property(left)), Some(Step::Property(right))) => left == right,
        (Some(Step::DynamicProperty(_)), Some(Step::Property(_) | Step::DynamicProperty(_)))
        | (Some(Step::Property(_)), Some(Step::DynamicProperty(_)))
        | (Some(Step::Index(_)), Some(Step::Index(_))) => true,
        (None, None) => match (path.base, subject.base) {
            (
                PathBase::NamedStaticProperty { name: left, .. },
                PathBase::NamedStaticProperty { name: right, .. },
            ) => left == right,
            _ => true,
        },
        // `$GLOBALS['rows']`, or the array that holds the element.
        _ => matches!(path.base, PathBase::Globals | PathBase::GlobalNamed { .. }),
    }
}

/// Whether PHP code of another function runs, which can read the variable
/// under another name.
fn runs_other_code(
    instruction: Instruction,
    symbols: &[Symbol],
    natives: Option<&crate::NativeFunctions<'_>>,
) -> bool {
    use Instruction as I;
    match instruction {
        I::InitCall { function } => {
            let Some((symbol, natives)) = symbols.get(function.index()).zip(natives) else {
                return true;
            };
            let name = symbol.fallback.as_deref().unwrap_or(&symbol.name);
            matches!(name, "compact" | "get_defined_vars") || (natives.lookup)(name).is_none()
        }
        I::InitMethodCall { .. }
        | I::InitStaticCall { .. }
        | I::InitDynamicCall { .. }
        | I::InitUserCallback { .. }
        | I::DynamicMethodCall { .. }
        | I::StaticCall { .. }
        | I::New { .. }
        | I::NewDynamic { .. }
        // A native function calls it.
        | I::MakeClosure { .. }
        | I::MakeCallable { .. }
        | I::Include { .. }
        | I::Eval { .. }
        | I::Yield { .. }
        | I::YieldFrom { .. } => true,
        _ => false,
    }
}
