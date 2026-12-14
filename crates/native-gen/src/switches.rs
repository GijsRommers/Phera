//! `switch` statements over literal cases, found in the bytecode so that
//! generated code can jump to the matching case with one `match` where the
//! interpreter compares the subject with one case after the other. Both the
//! canonical bodies (`lower.rs`) and the direct forms (`direct_lower.rs`)
//! use these finders; each writes its own `match`.

use phera_bytecode::{BinaryOp, CompiledUnit, Constant, Function, Instruction, Reg};

/// Fewer cases than this stay a run of comparisons.
const MIN_SWITCH_CASES: usize = 4;

/// `switch ($op) { case 0: ... case 1: ... }`: a run of
/// `BinaryIntBranchIf ==` on one register. An integer subject equals an
/// integer case exactly when the two are the same number.
pub(crate) struct IntSwitch {
    pub subject: Reg,
    /// Each case value once, the first occurrence's target (the first one
    /// wins in PHP too).
    pub cases: Vec<(i32, u32)>,
    /// Where the `switch` goes when no case matched, if known.
    pub default: Option<u32>,
}

/// `switch ($name) { case 'year': ... }`: a run of `LoadConst $t, 'case';
/// BinaryBranchIf == $subject, $t`. When no case is a numeric string, a
/// string subject equals a case exactly when their bytes are the same (PHP
/// compares two strings as numbers only when both are numeric).
pub(crate) struct StrSwitch<'a> {
    pub subject: Reg,
    /// The register each comparison loads its case into. After a `match`
    /// the generated code leaves it holding the case the interpreter's last
    /// comparison loaded.
    pub temp: Reg,
    /// Each case's bytes once, in order; a repeated case is never chosen.
    pub cases: Vec<StrCase<'a>>,
    /// Where the `switch` goes when no case matched, if known.
    pub default: Option<u32>,
    /// The `LoadConst` of the last comparison (with repeats), which is what
    /// `temp` holds when no case matched.
    pub last_load: (u32, u32),
}

pub(crate) struct StrCase<'a> {
    /// The `LoadConst` of this case: its position and its constant.
    pub load_ip: u32,
    pub constant: u32,
    pub bytes: &'a [u8],
    pub target: u32,
}

/// The integer `switch` whose first comparison is at `ip`.
pub(crate) fn int_switch(function: &Function, ip: u32) -> Option<IntSwitch> {
    use Instruction as I;
    let insts = &function.instructions;
    let at = ip as usize;
    let I::BinaryIntBranchIf {
        op: BinaryOp::Equal,
        lhs: subject,
        ..
    } = insts[at]
    else {
        return None;
    };
    let same = |inst: &Instruction| matches!(*inst, I::BinaryIntBranchIf { op: BinaryOp::Equal, lhs, .. } if lhs == subject);
    if at > 0 && same(&insts[at - 1]) {
        return None;
    }
    let run: Vec<(i32, u32)> = insts[at..]
        .iter()
        .take_while(|inst| same(inst))
        .filter_map(|inst| match *inst {
            I::BinaryIntBranchIf { rhs, target, .. } => Some((rhs, target.0)),
            _ => None,
        })
        .collect();
    if run.len() < MIN_SWITCH_CASES {
        return None;
    }
    let default = switch_default(function, at + run.len());
    let mut cases: Vec<(i32, u32)> = Vec::with_capacity(run.len());
    for (value, target) in run {
        if !cases.iter().any(|&(seen, _)| seen == value) {
            cases.push((value, target));
        }
    }
    Some(IntSwitch {
        subject,
        cases,
        default,
    })
}

/// The string `switch` whose first comparison is at `ip`. `is_block_start`
/// says whether an instruction starts a block of the code being written:
/// the first case's load must run in the comparison's block.
pub(crate) fn string_switch<'a>(
    unit: &'a CompiledUnit,
    function: &Function,
    ip: u32,
    is_block_start: impl Fn(u32) -> bool,
) -> Option<StrSwitch<'a>> {
    use Instruction as I;
    let insts = &function.instructions;
    let at = ip as usize;
    if let I::BinaryConstBranchIf { .. } = insts[at] {
        return literal_switch(unit, function, at);
    }
    let I::BinaryBranchIf {
        op: BinaryOp::Equal,
        lhs: subject,
        rhs: temp,
        ..
    } = insts[at]
    else {
        return None;
    };
    if at == 0 || subject == temp || is_block_start(ip) {
        return None;
    }
    let pair = |load: usize| match (insts.get(load), insts.get(load + 1)) {
        (
            Some(&I::LoadConst { dst, constant }),
            Some(&I::BinaryBranchIf {
                op: BinaryOp::Equal,
                lhs,
                rhs,
                target,
            }),
        ) if dst == temp && lhs == subject && rhs == temp => Some((constant, target.0)),
        _ => None,
    };
    if at >= 3 && pair(at - 3).is_some() {
        return None;
    }
    let mut cases: Vec<StrCase<'a>> = Vec::new();
    let mut count = 0;
    let mut last_load = (0, 0);
    let mut load = at - 1;
    while let Some((constant, target)) = pair(load) {
        let bytes = case_string(unit, constant.index())?;
        count += 1;
        last_load = (load as u32, constant.0);
        if !cases.iter().any(|case| case.bytes == bytes) {
            cases.push(StrCase {
                load_ip: load as u32,
                constant: constant.0,
                bytes,
                target,
            });
        }
        load += 2;
    }
    if count < MIN_SWITCH_CASES {
        return None;
    }
    Some(StrSwitch {
        subject,
        temp,
        cases,
        default: switch_default(function, load),
        last_load,
    })
}

/// [`string_switch`] of a run of `BinaryConstBranchIf == $subject, 'case'`,
/// which compare with their literals where they are: each comparison is its
/// own case's "load".
fn literal_switch<'a>(
    unit: &'a CompiledUnit,
    function: &Function,
    at: usize,
) -> Option<StrSwitch<'a>> {
    use Instruction as I;
    let insts = &function.instructions;
    let I::BinaryConstBranchIf {
        op: BinaryOp::Equal,
        lhs: subject,
        rhs: temp,
        ..
    } = insts[at]
    else {
        return None;
    };
    let case = |position: usize| match insts.get(position) {
        Some(&I::BinaryConstBranchIf {
            op: BinaryOp::Equal,
            lhs,
            rhs,
            constant,
            target,
        }) if lhs == subject && rhs == temp => Some((constant, target.0)),
        _ => None,
    };
    if subject == temp || (at > 0 && case(at - 1).is_some()) {
        return None;
    }
    let mut cases: Vec<StrCase<'a>> = Vec::new();
    let mut count = 0;
    let mut last_load = (0, 0);
    let mut position = at;
    while let Some((constant, target)) = case(position) {
        let bytes = case_string(unit, constant.index())?;
        count += 1;
        last_load = (position as u32, constant.0);
        if !cases.iter().any(|case| case.bytes == bytes) {
            cases.push(StrCase {
                load_ip: position as u32,
                constant: constant.0,
                bytes,
                target,
            });
        }
        position += 1;
    }
    if count < MIN_SWITCH_CASES {
        return None;
    }
    Some(StrSwitch {
        subject,
        temp,
        cases,
        default: switch_default(function, position),
        last_load,
    })
}

/// Where a `switch` goes when no case matched: the `Jump` after its
/// comparisons.
fn switch_default(function: &Function, after: usize) -> Option<u32> {
    match function.instructions.get(after) {
        Some(&Instruction::Jump { target }) => Some(target.0),
        _ => None,
    }
}

/// The bytes of string literal `constant` when it is a case a `match` may
/// compare byte for byte: not a numeric string. Conservatively, after
/// leading whitespace it must not start like a number.
fn case_string(unit: &CompiledUnit, constant: usize) -> Option<&[u8]> {
    let Some(Constant::String(bytes)) = unit.constants.get(constant) else {
        return None;
    };
    let first = bytes
        .iter()
        .find(|byte| !matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c));
    match first {
        Some(byte) if byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b'.') => None,
        _ => Some(bytes),
    }
}
