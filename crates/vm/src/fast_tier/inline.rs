//! Small functions inside the loop that calls them.
//!
//! ```php
//! function scaled(int $x, $by = 3) { return $x * $by % 1000; }
//! for ($i = 0; $i < $n; $i++) { $sum += scaled($i); }
//! ```
//!
//! A call that Tier 2 makes ([`Op::CallFast`]) costs more than such a body.
//! When a function is compiled, the calls of a function that only calculates
//! are replaced by the ops of that function, with its registers above the
//! caller's frame, where they would have been anyway:
//!
//! ```text
//!     JumpIfNotNull $i, int, call   the type of a parameter
//!     …                             the body, reading $i where it is
//!     Move          $result, …      instead of its `return`
//!     Jump          end
//! call: CallFast                    for anything but the usual types
//! end:
//! ```
//!
//! The body changes nothing but its own registers until it has the result.
//! Where one of its ops finds a value it does not take, the interpreter makes
//! the call from its start: every op has the bytecode position of the call.
//! So a body with a loop, a call, or a write to anything else stays a call.

use std::sync::Arc;

use smallvec::SmallVec;

use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::fast_tier::lower::{remap_fast_op_target, set_fast_op_target};
use crate::fast_tier::named_calls::BoundNames;
use crate::fast_tier::scalar_loop::fast_op_branch_target;
use crate::fast_tier::{
    CALL_ASSIGNS, CALL_COPIES, CMP_IDENT, CMP_NOT_IDENT, FastFunction, FastOp, Op, TAG_BOOL,
    TAG_CONST, TAG_FLOAT, TAG_INT, TAG_NULL, TAG_UNINIT,
};

/// The longest function that goes into its callers, in instructions and then
/// in ops.
const MAX_INSTRUCTIONS: usize = 32;
const MAX_OPS: usize = 24;
/// How deep functions go into each other.
const MAX_DEPTH: usize = 3;
/// Above this many ops, a function takes in no others.
const MAX_CALLER_OPS: usize = 4096;

/// The code of a function that is being compiled.
pub(super) struct Caller<'a> {
    pub(super) index: FunctionIndex,
    /// Its registers, and how many there can be above them.
    pub(super) registers: usize,
    pub(super) room: usize,
    pub(super) depth: usize,
    pub(super) ops: &'a mut Vec<FastOp>,
    pub(super) bc_ip: &'a mut Vec<u32>,
    pub(super) bc_to_fast: &'a mut [u16],
    pub(super) f64_consts: &'a mut Vec<f64>,
}

/// What came of [`Caller::inline_calls`].
#[derive(Default)]
pub(super) struct Inlined {
    /// How many registers above the frame the bodies use.
    pub(super) registers: usize,
    pub(super) bound_names: BoundNames,
}

impl Caller<'_> {
    /// Puts the functions that only calculate in the place of their calls.
    pub(super) fn inline_calls(&mut self, code: &CodeTable) -> Inlined {
        let mut inlined = Inlined::default();
        if self.depth >= MAX_DEPTH || self.ops.len() > MAX_CALLER_OPS {
            return inlined;
        }
        let mut callees = SmallVec::<[(FunctionIndex, Option<Arc<FastFunction>>); 4]>::new();
        let mut bodies = Vec::new();
        for at in 0..self.ops.len() {
            let call = self.ops[at];
            if call.op != Op::CallFast {
                continue;
            }
            let function = FunctionIndex(call.imm as u32);
            let known = callees.iter().position(|(index, _)| *index == function);
            let known = known.unwrap_or_else(|| {
                callees.push((function, self.small_function(code, function)));
                callees.len() - 1
            });
            let Some(callee) = &callees[known].1 else {
                continue;
            };
            let same_file = callee.unit == code.facts(self.index).unit_first;
            let Some(body) = Body::of(callee, call, self.registers, same_file)
                .filter(|body| body.registers <= self.room)
            else {
                continue;
            };
            inlined.registers = inlined.registers.max(body.registers);
            inlined.bound_names = inlined.bound_names.max(callee.bound_names);
            bodies.push((at, body.write(callee, call, self.f64_consts)));
        }
        self.replace(&bodies);
        inlined
    }

    /// `function` compiled, if it can be small enough.
    fn small_function(
        &self,
        code: &CodeTable,
        function: FunctionIndex,
    ) -> Option<Arc<FastFunction>> {
        let facts = code.facts(function);
        if function == self.index
            || facts.instructions.len() > MAX_INSTRUCTIONS
            || facts.shape() != FunctionShape::Plain
            || !facts.takes_values_only()
            || !code.is_for_fast_tier(function)
        {
            return None;
        }
        super::lower::lower_small(code, function, self.depth + 1)
            .filter(|fast| fast.ops.len() <= MAX_OPS && fast.loops == 0)
    }

    /// Replaces the op at each position by the ops it comes with, whose jumps
    /// count from the first of them.
    fn replace(&mut self, bodies: &[(usize, Vec<FastOp>)]) {
        let added: usize = bodies.iter().map(|(_, body)| body.len()).sum();
        if bodies.is_empty() || self.ops.len() + added > MAX_CALLER_OPS * 2 {
            return;
        }
        let mut moved_to = Vec::with_capacity(self.ops.len() + 1);
        let mut ops = Vec::with_capacity(self.ops.len() + added);
        let mut bc_ip = Vec::with_capacity(self.ops.len() + added);
        let mut starts = SmallVec::<[usize; 8]>::new();
        let mut next = bodies.iter().peekable();
        for (at, &op) in self.ops.iter().enumerate() {
            moved_to.push(ops.len());
            match next.next_if(|(position, _)| *position == at) {
                Some((_, body)) => {
                    starts.push(ops.len());
                    ops.extend_from_slice(body);
                }
                None => ops.push(op),
            }
            bc_ip.resize(ops.len(), self.bc_ip[at]);
        }
        moved_to.push(ops.len());

        let mut spans = starts.iter().zip(bodies).peekable();
        let mut at = 0;
        while at < ops.len() {
            if let Some((&start, (_, body))) = spans.next_if(|(start, _)| **start == at) {
                let positions: SmallVec<[usize; 64]> = (start..=start + body.len()).collect();
                for op in &mut ops[start..start + body.len()] {
                    remap_fast_op_target(op, &positions);
                }
                at += body.len();
            } else {
                remap_fast_op_target(&mut ops[at], &moved_to);
                at += 1;
            }
        }
        for entry in self
            .bc_to_fast
            .iter_mut()
            .filter(|entry| **entry != u16::MAX)
        {
            *entry = moved_to[*entry as usize] as u16;
        }
        *self.ops = ops;
        *self.bc_ip = bc_ip;
    }
}

/// One bit per tag of a value outside the heap.
type Tags = u8;

const SCALARS: Tags = 1 << TAG_NULL | 1 << TAG_BOOL | 1 << TAG_INT | 1 << TAG_FLOAT;
const NUMBERS: Tags = 1 << TAG_INT | 1 << TAG_FLOAT;
const ANY: Tags = u8::MAX;

/// What an op of a function that only calculates does with registers.
struct Effect {
    /// The register it writes, and the tags its value can have.
    writes: Option<(u8, Tags)>,
    reads: SmallVec<[u8; 3]>,
    /// Whether it leaves Tier 2 when one of `reads` is a heap value.
    refuses_heap: bool,
}

impl Effect {
    /// `None` for an op that may do anything else.
    fn of(op: FastOp) -> Option<Effect> {
        let effect = |writes, reads: &[u8], refuses_heap| {
            Some(Effect {
                writes,
                reads: SmallVec::from_slice(reads),
                refuses_heap,
            })
        };
        let (a, b, c) = (op.a, op.b, op.c);
        match op.op {
            Op::AddF64 | Op::SubF64 | Op::MulF64 | Op::DivF64 => {
                effect(Some((a, NUMBERS)), &[b, c], true)
            }
            Op::AddNum | Op::SubNum | Op::MulNum | Op::DivNum => {
                effect(Some((a, NUMBERS)), &[b, c], true)
            }
            Op::ModInt | Op::BitAnd | Op::BitOr | Op::BitXor | Op::Shl | Op::Shr => {
                effect(Some((a, 1 << TAG_INT)), &[b, c], true)
            }
            Op::AddF64Imm | Op::SubF64Imm | Op::MulF64Imm => effect(Some((a, NUMBERS)), &[b], true),
            Op::AddImm | Op::SubImm | Op::MulImm | Op::NegNum => {
                effect(Some((a, NUMBERS)), &[b], true)
            }
            Op::ModImm
            | Op::BitAndImm
            | Op::BitOrImm
            | Op::BitXorImm
            | Op::ShlImm
            | Op::ShrImm
            | Op::BitNotInt => effect(Some((a, 1 << TAG_INT)), &[b], true),
            Op::AddAssign | Op::SubAssign | Op::MulAssign => {
                effect(Some((a, NUMBERS)), &[a, b], true)
            }
            Op::MulAddAssign => effect(Some((a, NUMBERS)), &[a, b, c], true),
            Op::IncLocalFast | Op::DecLocalFast => effect(Some((a, NUMBERS)), &[a], true),
            Op::CastInt | Op::StrLen => effect(Some((a, 1 << TAG_INT)), &[b], false),
            Op::CastFloat => effect(Some((a, 1 << TAG_FLOAT)), &[b], false),
            Op::CastBool | Op::NotBool => effect(Some((a, 1 << TAG_BOOL)), &[b], false),
            Op::CmpNum => effect(Some((a, 1 << TAG_BOOL)), &[b, c], false),
            Op::Move | Op::Assign | Op::AssignTake => effect(Some((a, ANY)), &[b], false),
            Op::LoadInt => effect(Some((a, 1 << TAG_INT)), &[], false),
            Op::LoadF64 => effect(Some((a, 1 << TAG_FLOAT)), &[], false),
            Op::LoadBool => effect(Some((a, 1 << TAG_BOOL)), &[], false),
            Op::LoadNull => effect(Some((a, 1 << TAG_NULL)), &[], false),
            Op::LoadConstRef => effect(Some((a, 1 << TAG_CONST)), &[], false),
            Op::Clear => effect(Some((a, 0)), &[], false),
            Op::Jump | Op::RetIntImm | Op::ReturnNull => effect(None, &[], false),
            Op::JumpIf | Op::JumpIfNot | Op::JumpIfNull | Op::JumpIfNotNull | Op::ReturnReg => {
                effect(None, &[a], false)
            }
            Op::BranchCmp => {
                let same = matches!(a & 0x0f, CMP_IDENT | CMP_NOT_IDENT);
                effect(None, &[b, c], !same)
            }
            Op::BranchLtImm
            | Op::BranchLeImm
            | Op::BranchGtImm
            | Op::BranchGeImm
            | Op::BranchEqImm
            | Op::BranchNeImm
            | Op::BranchIdentImm
            | Op::BranchNotIdentImm => effect(None, &[a], false),
            _ => None,
        }
    }
}

/// A function in the place of one call: where its registers are.
struct Body {
    /// One bit per op that the call can get to.
    reached: u32,
    /// Where the arguments are, how many, and whether they stay there.
    first: u8,
    count: u8,
    stays: bool,
    /// The caller's registers.
    above: u8,
    /// One bit per parameter: those the function writes, and those that hold
    /// no heap value once it has a result.
    written: u32,
    scalar: u32,
    /// How many registers above the caller's it takes.
    registers: usize,
}

const _: () = assert!(MAX_OPS <= u32::BITS as usize);

/// The tags in `tags` with which one or two tests can tell a value.
fn testable(tags: Tags) -> bool {
    tags & !SCALARS == 0 && matches!(tags.count_ones(), 1 | 2)
}

/// Where a parameter with a default starts: whether the call passed it is
/// known here.
fn passed_test(op: FastOp) -> Option<u8> {
    (op.op == Op::JumpIfNotNull && op.c == TAG_UNINIT).then_some(op.a)
}

impl Body {
    /// Whether, and how, `callee` can be in the place of `call`.
    fn of(callee: &FastFunction, call: FastOp, registers: usize, same_file: bool) -> Option<Body> {
        let count = call.c & !(CALL_COPIES | CALL_ASSIGNS);
        if !callee.takes(count as usize)
            || count > 16
            || callee.ops.len() > MAX_OPS
            || callee.accepts.len() > 32
        {
            return None;
        }
        let mut body = Body {
            reached: 0,
            first: call.b,
            count,
            stays: call.c & CALL_COPIES != 0,
            above: u8::try_from(registers).ok()?,
            written: 0,
            scalar: 0,
            registers: count as usize,
        };
        body.reach(&callee.ops)?;

        for (at, &op) in callee.ops.iter().enumerate() {
            if !body.is_reached(at) || passed_test(op).is_some() {
                continue;
            }
            let effect = Effect::of(op)?;
            if op.op == Op::LoadConstRef && !same_file {
                return None;
            }
            for &register in effect
                .reads
                .iter()
                .chain(effect.writes.iter().map(|(to, _)| to))
            {
                body.registers = body.registers.max(register as usize + 1);
            }
            if let Some((register, _)) = effect.writes
                && register < count
            {
                body.written |= 1 << register;
            }
        }
        body.scalar = body.proven(&callee.ops);
        for parameter in 0..count {
            let accepts = callee.accepts[parameter as usize];
            if accepts & SCALARS != SCALARS || accepts >> TAG_CONST & 1 == 0 {
                if !testable(accepts) {
                    return None;
                }
                body.scalar |= 1 << parameter;
            }
        }

        // An argument that leaves its register may have to be destroyed, and
        // so may a copy of it. That is for the call to do.
        let all = (1u32 << count) - 1;
        let copied = callee
            .ops
            .iter()
            .enumerate()
            .fold(body.written, |copied, (at, op)| {
                let copies = matches!(op.op, Op::Move | Op::Assign | Op::AssignTake)
                    && body.is_reached(at)
                    && op.b < count;
                copied | u32::from(copies) << (op.b & 31)
            });
        let owned = if body.stays { copied } else { all };
        if owned & all & !body.scalar != 0 {
            return None;
        }
        // Every value it returns has to be told by its tag, and the arguments
        // must still be there for the call if it is another.
        for (at, &op) in callee.ops.iter().enumerate() {
            if !body.is_reached(at) {
                continue;
            }
            let fits = match op.op {
                Op::RetIntImm => callee.returns >> TAG_INT & 1 != 0,
                Op::ReturnNull => callee.returns >> TAG_NULL & 1 != 0,
                Op::ReturnReg => {
                    body.returns_as_is(callee, op.a)
                        || (testable(callee.returns)
                            && (body.first != body.above || body.written == 0))
                }
                _ => true,
            };
            if !fits {
                return None;
            }
        }
        (body.above as usize + body.registers < 255).then_some(body)
    }

    fn is_reached(&self, at: usize) -> bool {
        self.reached >> at & 1 != 0
    }

    /// Finds the ops that the call can get to. `None` when there is a loop, or
    /// a register that is read where it may not have a value: the caller's
    /// registers above its frame still hold those of another body.
    fn reach(&mut self, ops: &[FastOp]) -> Option<()> {
        // One bit per register: those with a value on every way to an op.
        let mut filled = [None::<u64>; MAX_OPS + 1];
        filled[0] = Some((1 << self.count) - 1);
        for (at, &op) in ops.iter().enumerate() {
            let Some(before) = filled[at] else {
                continue;
            };
            self.reached |= 1 << at;
            let mut lead = |to: usize, after: u64| {
                if to > at {
                    filled[to] = Some(filled[to].map_or(after, |known| known & after));
                }
            };
            if let Some(parameter) = passed_test(op) {
                let passed = parameter < self.count;
                lead(if passed { op.imm as usize } else { at + 1 }, before);
                continue;
            }
            let effect = Effect::of(op)?;
            let has_value = |&register: &u8| register < 64 && before >> register & 1 != 0;
            if !effect.reads.iter().all(has_value) {
                return None;
            }
            let after = match effect.writes {
                Some((register, _)) if register >= 64 => return None,
                Some((register, _)) if op.op == Op::Clear => before & !(1 << register),
                Some((register, _)) => before | 1 << register,
                None => before,
            };
            let target = fast_op_branch_target(op);
            if target.is_some_and(|target| target <= at || target > ops.len()) {
                return None;
            }
            if let Some(target) = target {
                lead(target, after);
            }
            if !matches!(
                op.op,
                Op::Jump | Op::ReturnReg | Op::ReturnNull | Op::RetIntImm
            ) {
                lead(at + 1, after);
            }
        }
        // Nothing may go past the last op.
        filled[ops.len()].is_none().then_some(())
    }

    /// The parameters that an op refuses if they are heap values, on every way
    /// to a result.
    fn proven(&self, ops: &[FastOp]) -> u32 {
        let mut proven = 0;
        let mut at = 0;
        while let Some(&op) = ops.get(at) {
            if let Some(parameter) = passed_test(op) {
                let passed = parameter < self.count;
                at = if passed { op.imm as usize } else { at + 1 };
                continue;
            }
            if let Some(effect) = Effect::of(op)
                && effect.refuses_heap
            {
                let read = effect
                    .reads
                    .iter()
                    .filter(|&&register| register < self.count);
                proven |= read.fold(0, |read, register| read | 1 << register);
            }
            // A parameter that was written before holds another value.
            if Effect::of(op).is_none_or(|effect| {
                effect
                    .writes
                    .is_some_and(|(register, _)| register < self.count)
            }) {
                break;
            }
            match op.op {
                Op::Jump => at = op.imm as usize,
                Op::ReturnReg | Op::ReturnNull | Op::RetIntImm => break,
                _ if fast_op_branch_target(op).is_some() => break,
                _ => at += 1,
            }
        }
        proven
    }

    /// Whether the declared return type takes any value that `register` can
    /// have, as it is.
    fn returns_as_is(&self, callee: &FastFunction, register: u8) -> bool {
        let any = SCALARS | 1 << TAG_CONST;
        if callee.returns & any == any {
            return true;
        }
        let is_parameter = register < self.count;
        let mut tags = match is_parameter {
            true => callee.accepts[register as usize],
            false => 0,
        };
        for (at, &op) in callee.ops.iter().enumerate() {
            if self.is_reached(at)
                && passed_test(op).is_none()
                && let Some(effect) = Effect::of(op)
                && let Some((to, written)) = effect.writes
                && to == register
            {
                tags |= written;
            }
        }
        tags & !callee.returns == 0
    }

    /// Where the function's `register` is in the caller.
    fn at(&self, register: u8) -> u8 {
        if register < self.count && self.written >> register & 1 == 0 {
            self.first + register
        } else {
            self.above + register
        }
    }

    /// The ops for the place of `call`, with jumps that count from the first.
    fn write(&self, callee: &FastFunction, call: FastOp, f64_consts: &mut Vec<f64>) -> Vec<FastOp> {
        let mut out = Output::default();
        for parameter in 0..self.count {
            let accepts = callee.accepts[parameter as usize];
            if testable(accepts) {
                out.test(self.first + parameter, accepts);
            }
        }
        for parameter in (0..self.count).filter(|at| self.written >> at & 1 != 0) {
            let (to, from) = (self.above + parameter, self.first + parameter);
            if to != from {
                out.ops.push(FastOp::new(Op::Move, to, from, 0, 0));
            }
        }

        let mut positions = SmallVec::<[usize; MAX_OPS]>::new();
        for (at, &op) in callee.ops.iter().enumerate() {
            positions.push(out.ops.len());
            if !self.is_reached(at) {
                continue;
            }
            if let Some(parameter) = passed_test(op) {
                if parameter < self.count {
                    out.jump(FastOp::new(Op::Jump, 0, 0, 0, 0), To::Body(op.imm as usize));
                }
                continue;
            }
            let result = match op.op {
                Op::RetIntImm => FastOp::new(Op::LoadInt, call.a, 0, 0, op.imm),
                Op::ReturnNull => FastOp::new(Op::LoadNull, call.a, 0, 0, 0),
                Op::ReturnReg => {
                    let from = self.at(op.a);
                    if !self.returns_as_is(callee, op.a) {
                        out.test(from, callee.returns & SCALARS);
                    }
                    FastOp::new(Op::Move, call.a, from, 0, 0)
                }
                // What it holds is no heap value.
                Op::Clear => continue,
                _ => {
                    let op = self.moved(op, callee, f64_consts);
                    match fast_op_branch_target(op) {
                        Some(target) => out.jump(op, To::Body(target)),
                        None => out.ops.push(op),
                    }
                    continue;
                }
            };
            out.ops.push(result);
            if !self.stays && self.first != self.above {
                let arguments = self.first..self.first + self.count;
                let left = arguments.filter(|&register| register != call.a);
                out.ops
                    .extend(left.map(|register| FastOp::new(Op::Clear, register, 0, 0, 0)));
            }
            out.jump(FastOp::new(Op::Jump, 0, 0, 0, 0), To::End);
        }
        self.write_results_directly(&mut out, &positions);
        out.finish(call, &positions)
    }

    /// `$t = $a + $b; return $t;`: the op that works out the result writes it
    /// where the call wants it.
    fn write_results_directly(&self, out: &mut Output, positions: &[usize]) {
        for at in 1..out.ops.len() {
            let (before, result) = (out.ops[at - 1], out.ops[at]);
            let is_result = result.op == Op::Move
                && result.a < self.above
                && result.b >= self.above
                && before.a == result.b
                && writes_only(before);
            // Another way can lead to the `return` with another value.
            let is_target = out
                .jumps
                .iter()
                .any(|&(_, to)| matches!(to, To::Body(target) if positions[target] == at));
            if is_result && !is_target {
                out.ops[at - 1].a = result.a;
                out.ops[at] = FastOp::new(Op::Jump, 0, 0, 0, 0);
                out.jumps.push((at, To::Op(at + 1)));
            }
        }
    }

    /// `op` with the caller's registers.
    fn moved(&self, op: FastOp, callee: &FastFunction, f64_consts: &mut Vec<f64>) -> FastOp {
        let FastOp { a, b, c, imm, .. } = op;
        match op.op {
            Op::LoadF64 => {
                let value = callee.f64_consts[imm as usize];
                let known = f64_consts
                    .iter()
                    .position(|at| at.to_bits() == value.to_bits());
                let number = known.unwrap_or_else(|| {
                    f64_consts.push(value);
                    f64_consts.len() - 1
                });
                FastOp::new(Op::LoadF64, self.at(a), 0, 0, number as i32)
            }
            Op::LoadInt | Op::LoadBool | Op::LoadNull | Op::LoadConstRef => FastOp {
                a: self.at(a),
                ..op
            },
            Op::Jump => op,
            // The callee's registers are its own, and those of its arguments
            // are not: nothing is taken from them.
            Op::Move | Op::Assign | Op::AssignTake => {
                FastOp::new(Op::Move, self.at(a), self.at(b), 0, 0)
            }
            Op::AddAssign | Op::SubAssign | Op::MulAssign => {
                FastOp::new(op.op, self.at(a), self.at(b), 0, imm)
            }
            Op::BranchCmp => FastOp {
                b: self.at(b),
                c: self.at(c),
                ..op
            },
            _ if fast_op_branch_target(op).is_some() => FastOp {
                a: self.at(a),
                ..op
            },
            Op::IncLocalFast | Op::DecLocalFast => FastOp {
                a: self.at(a),
                ..op
            },
            _ => {
                let three = Effect::of(op).is_some_and(|effect| effect.reads.len() > 1);
                let c = if three { self.at(c) } else { c };
                FastOp::new(op.op, self.at(a), self.at(b), c, imm)
            }
        }
    }
}

/// Where a jump goes, while the ops are being written.
#[derive(Clone, Copy)]
enum To {
    /// To an op of the function.
    Body(usize),
    /// To an op written here.
    Op(usize),
    /// To the call itself, which nothing has been done for yet.
    Call,
    End,
}

/// The ops that replace a call.
#[derive(Default)]
struct Output {
    ops: Vec<FastOp>,
    jumps: Vec<(usize, To)>,
}

impl Output {
    fn jump(&mut self, op: FastOp, to: To) {
        self.jumps.push((self.ops.len(), to));
        self.ops.push(op);
    }

    /// Goes on if the value in `register` has one of `tags`, which are one or
    /// two, and otherwise makes the call.
    fn test(&mut self, register: u8, tags: Tags) {
        let mut tags = (TAG_NULL..=TAG_FLOAT).filter(|tag| tags >> tag & 1 != 0);
        let (first, second) = (tags.next().unwrap_or(TAG_NULL), tags.next());
        if let Some(second) = second {
            let fits = To::Op(self.ops.len() + 2);
            self.jump(FastOp::new(Op::JumpIfNull, register, 0, second, 0), fits);
        }
        self.jump(
            FastOp::new(Op::JumpIfNotNull, register, 0, first, 0),
            To::Call,
        );
    }

    /// The ops with `call` after them, if one goes there, and without the
    /// jumps to the next op. `positions` has where each op of the function is.
    fn finish(mut self, call: FastOp, positions: &[usize]) -> Vec<FastOp> {
        let call_at = self.ops.len();
        if self.jumps.iter().any(|(_, to)| matches!(to, To::Call)) {
            self.ops.push(call);
        }
        let end = self.ops.len();
        let mut targets = vec![None; end];
        for (at, to) in self.jumps {
            targets[at] = Some(match to {
                To::Body(target) => positions[target],
                To::Op(target) => target,
                To::Call => call_at,
                To::End => end,
            });
        }
        let is_kept = |at: usize| self.ops[at].op != Op::Jump || targets[at] != Some(at + 1);
        let mut moved_to = Vec::with_capacity(end + 1);
        let mut kept = 0;
        for at in 0..end {
            moved_to.push(kept);
            kept += usize::from(is_kept(at));
        }
        moved_to.push(kept);
        let ops = (0..end).filter(|&at| is_kept(at)).map(|at| {
            let mut op = self.ops[at];
            if let Some(target) = targets[at] {
                set_fast_op_target(&mut op, moved_to[target]);
            }
            op
        });
        ops.collect()
    }
}

/// Whether `op` writes its register `a` without reading it first.
fn writes_only(op: FastOp) -> bool {
    Effect::of(op).is_some_and(|effect| {
        effect.writes.is_some_and(|(to, _)| to == op.a)
            && !matches!(
                op.op,
                Op::AddAssign
                    | Op::SubAssign
                    | Op::MulAssign
                    | Op::MulAddAssign
                    | Op::IncLocalFast
                    | Op::DecLocalFast
            )
    })
}
