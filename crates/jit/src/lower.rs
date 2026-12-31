//! One SSA pair per touched register. Hints pick a specialization, never
//! establish correctness: each consumer guards the actual incoming tag.
//! The shared exit block gets the SSA state *before* a failing instruction.

use cranelift_codegen::ir::{
    Block, FuncRef, Function, InstBuilder, MemFlagsData, Value,
    condcodes::{FloatCC, IntCC},
    types::{F64, I64},
};
use cranelift_codegen::isa::TargetFrontendConfig;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use phera_bytecode::{BinaryOp as Op, BuiltinUnary, IncDec, Reg, Target, TypeMask};

use super::{BOOL, FLOAT, I, INPUTS, INT, NULL, Plan, REGS, STRING, UNDEF, Window, indices};

#[derive(Clone, Copy)]
struct Pair<T> {
    tag: T,
    bits: T,
}

type Scalar = Pair<Value>;

struct Lower<'a> {
    b: FunctionBuilder<'a>,
    vars: [Option<Pair<Variable>>; REGS],
    hints: [u64; REGS + INPUTS],
    budget: Variable,
    round_calls: i64,
    exit: Block,
    ip: usize,
    helper: Option<FuncRef>,
    slots: Value,
}

fn slot(i: usize) -> Pair<i32> {
    assert!(i < REGS + INPUTS);
    Pair {
        bits: (std::mem::offset_of!(Window, bits) + 8 * i) as i32,
        tag: (std::mem::offset_of!(Window, tags) + 8 * i) as i32,
    }
}

impl Lower<'_> {
    fn expression(&mut self, expr: super::expression::Expression, inputs: &[Scalar], getter: bool) {
        use super::expression::Kind;
        let first = inputs[0];
        let dst = expr.dst;
        match expr.kind {
            Kind::Isset { any } => {
                let mut present = self
                    .b
                    .ins()
                    .icmp_imm_s(IntCC::NotEqual, first.tag, NULL as i64);
                for input in &inputs[1..] {
                    let other = self
                        .b
                        .ins()
                        .icmp_imm_s(IntCC::NotEqual, input.tag, NULL as i64);
                    present = if any {
                        self.b.ins().bor(present, other)
                    } else {
                        self.b.ins().band(present, other)
                    };
                }
                let bits = self.b.ins().uextend(I64, present);
                self.set(dst, BOOL, bits);
            }
            Kind::Coalesce => {
                let found = self
                    .b
                    .ins()
                    .icmp_imm_s(IntCC::NotEqual, first.tag, NULL as i64);
                let tag = self.b.ins().select(found, first.tag, inputs[1].tag);
                let bits = self.b.ins().select(found, first.bits, inputs[1].bits);
                self.put(dst, Pair { tag, bits }, UNDEF);
            }
            Kind::Concat => {
                let mut n = self.int(0);
                for input in inputs {
                    let string = self
                        .b
                        .ins()
                        .icmp_imm_s(IntCC::Equal, input.tag, STRING as i64);
                    self.guard(string);
                    let bytes = self
                        .b
                        .ins()
                        .ushr_imm_s(input.bits, i64::from(super::LENGTH_SHIFT));
                    n = self.b.ins().iadd(n, bytes);
                }
                if getter {
                    let remaining = self.b.use_var(self.budget);
                    let fits = self
                        .b
                        .ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, 1);
                    self.guard(fits);
                    let remaining = self.b.ins().iadd_imm_s(remaining, -1);
                    self.b.def_var(self.budget, remaining);
                }
                self.set(dst, INT, n);
            }
        }
    }

    fn append(&mut self, ops: &[I], batch: super::append::Append) -> Option<()> {
        let super::append::Append {
            array,
            counter,
            map,
        } = batch;
        let [.., I::IncDecLocal { mode, dst, .. }, branch] = ops else {
            return None;
        };
        self.require(array, super::ARRAY);
        let first = self.require(counter, INT);
        let bound = match *branch {
            I::BinaryIntBranchIf { rhs, .. } => self.int(rhs.into()),
            I::BinaryBranchIf { rhs, .. } => self.require(rhs, INT),
            _ => return None,
        };
        // At the loop body the first append is unconditional. Incrementing
        // MAX would promote to float, so leave that entire round to PHP.
        let max = self.int(i64::MAX);
        let safe = self.b.ins().icmp(IntCC::NotEqual, first, max);
        self.guard(safe);
        // A signed interval may span more than i64::MAX elements. Its
        // unsigned width still fits u64, and the budget fits u32.
        let below = self.b.ins().icmp(IntCC::SignedLessThan, first, bound);
        let width = self.b.ins().isub(bound, first);
        let one = self.int(1);
        let needed = self.b.ins().select(below, width, one);
        let budget = self.b.use_var(self.budget);
        let more = self
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, needed, budget);
        let count = self.b.ins().select(more, budget, needed);
        let end = self.b.ins().iadd(first, count);
        let last = self.b.ins().iadd_imm_s(end, -1);
        if let Some((op, rhs, temp)) = map {
            // An affine expression is monotone. If both endpoints fit,
            // no intermediate operation can promote to a PHP float.
            let operand = self.int(rhs.into());
            self.binary(op, (first, INT), (operand, INT))?;
            let (value, _) = self.binary(op, (last, INT), (operand, INT))?;
            self.set(temp, INT, value);
        }
        let result = if *mode == IncDec::PostIncrement {
            last
        } else {
            end
        };
        self.set(counter, INT, end);
        self.set(*dst, INT, result);
        // Only taken backedges consume work. A partial batch resumes at
        // the loop header. A completed one skips the fused sequence.
        let taken = self.b.ins().iadd_imm_s(count, -1);
        let used = self.b.ins().select(more, count, taken);
        let remaining = self.b.ins().isub(budget, used);
        self.b.def_var(self.budget, remaining);
        let repeat = self.int(self.ip as i64);
        let done = self.int((self.ip + ops.len()) as i64);
        let resume = self.b.ins().select(more, repeat, done);
        self.b.ins().jump(self.exit, &[resume.into()]);
        Some(())
    }

    fn int(&mut self, n: i64) -> Value {
        self.b.ins().iconst(I64, n)
    }

    fn load(&mut self, ptr: Value, i: usize) -> Scalar {
        let at = slot(i);
        Scalar {
            tag: self.b.ins().load(I64, MemFlagsData::new(), ptr, at.tag),
            bits: self.b.ins().load(I64, MemFlagsData::new(), ptr, at.bits),
        }
    }

    fn get(&mut self, r: Reg) -> Scalar {
        let vars = self.vars[r.index()].unwrap();
        Scalar {
            tag: self.b.use_var(vars.tag),
            bits: self.b.use_var(vars.bits),
        }
    }

    fn put(&mut self, r: Reg, v: Scalar, hint: u64) {
        let vars = self.vars[r.index()].unwrap();
        self.b.def_var(vars.tag, v.tag);
        self.b.def_var(vars.bits, v.bits);
        self.hints[r.index()] = hint;
    }

    fn set(&mut self, r: Reg, tag: u64, bits: Value) {
        let tag_value = self.int(tag as i64);
        self.put(
            r,
            Scalar {
                tag: tag_value,
                bits,
            },
            tag,
        );
    }

    fn literal(&mut self, r: Reg, tag: u64, n: i64) {
        let bits = self.int(n);
        self.set(r, tag, bits);
    }

    fn leave(&mut self, ip: usize) {
        let resume = self.int(ip as i64);
        self.b.ins().jump(self.exit, &[resume.into()]);
    }

    fn guard(&mut self, ok: Value) {
        let next = self.b.create_block();
        let resume = self.int(self.ip as i64);
        self.b
            .ins()
            .brif(ok, next, &[], self.exit, &[resume.into()]);
        self.b.switch_to_block(next);
    }

    fn require_defined(&mut self, mask: u32) {
        for reg in indices(mask) {
            let tag = self.get(Reg(reg as u16)).tag;
            let present = self.b.ins().icmp_imm_s(IntCC::NotEqual, tag, UNDEF as i64);
            self.guard(present);
        }
    }

    fn require(&mut self, r: Reg, expected: u64) -> Value {
        let v = self.get(r);
        let ok = self
            .b
            .ins()
            .icmp_imm_s(IntCC::Equal, v.tag, expected as i64);
        self.guard(ok);
        v.bits
    }

    fn number(&mut self, r: Reg) -> (Value, u64) {
        let tag = if self.hints[r.index()] == FLOAT {
            FLOAT
        } else {
            INT
        };
        (self.require(r, tag), tag)
    }

    // Both signs of zero are false. NaN must reach PHP for its diagnostic.
    // String truth is precomputed on the borrowed input. Never cast objects.
    fn truth(&mut self, r: Reg, allow_string: bool) -> Value {
        let v = self.get(r);
        let tag = self.b.ins().iadd_imm_s(v.tag, -1);
        let limit = if allow_string { STRING } else { FLOAT };
        let ok = self
            .b
            .ins()
            .icmp_imm_s(IntCC::UnsignedLessThan, tag, limit as i64);
        self.guard(ok);
        let float = self.b.ins().icmp_imm_s(IntCC::Equal, v.tag, FLOAT as i64);
        let magnitude = self.b.ins().ishl_imm_s(v.bits, 1);
        let nan = self.b.ins().icmp_imm_s(
            IntCC::UnsignedGreaterThan,
            magnitude,
            (f64::INFINITY.to_bits() << 1) as i64,
        );
        let warns = self.b.ins().band(float, nan);
        let ok = self.b.ins().icmp_imm_s(IntCC::Equal, warns, 0);
        self.guard(ok);
        let bits = self.b.ins().select(float, magnitude, v.bits);
        let bits = if allow_string {
            let string = self.b.ins().icmp_imm_s(IntCC::Equal, v.tag, STRING as i64);
            let low = self.b.ins().band_imm_s(v.bits, 1);
            self.b.ins().select(string, low, bits)
        } else {
            bits
        };
        self.b.ins().icmp_imm_s(IntCC::NotEqual, bits, 0)
    }

    fn builtin(&mut self, op: BuiltinUnary, src: Reg, dst: Reg) -> Option<()> {
        match op {
            BuiltinUnary::Count | BuiltinUnary::Sizeof | BuiltinUnary::Strlen => {
                let expected = if op == BuiltinUnary::Strlen {
                    STRING
                } else {
                    super::ARRAY
                };
                let bits = self.require(src, expected);
                let len = self.b.ins().ushr_imm_s(bits, super::LENGTH_SHIFT as i64);
                self.set(dst, INT, len);
            }
            BuiltinUnary::TypeCheck(mask) => {
                let tag = self.get(src).tag;
                let defined = self.b.ins().icmp_imm_s(IntCC::NotEqual, tag, UNDEF as i64);
                self.guard(defined);
                let test = match mask {
                    TypeMask::NULL => NULL,
                    TypeMask::INT => INT,
                    TypeMask::FLOAT => FLOAT,
                    TypeMask::BOOL => BOOL,
                    TypeMask::STRING => STRING,
                    TypeMask::ARRAY => super::ARRAY,
                    TypeMask::OBJECT => super::OBJECT,
                    _ if mask
                        == TypeMask::BOOL
                            .union(TypeMask::INT)
                            .union(TypeMask::FLOAT)
                            .union(TypeMask::STRING) =>
                    {
                        let offset = self.b.ins().iadd_imm_s(tag, -(BOOL as i64));
                        let yes = self.b.ins().icmp_imm_s(
                            IntCC::UnsignedLessThanOrEqual,
                            offset,
                            (STRING - BOOL) as i64,
                        );
                        let bits = self.b.ins().uextend(I64, yes);
                        self.set(dst, BOOL, bits);
                        return Some(());
                    }
                    _ => return None,
                };
                let yes = self.b.ins().icmp_imm_s(IntCC::Equal, tag, test as i64);
                let bits = self.b.ins().uextend(I64, yes);
                self.set(dst, BOOL, bits);
            }
            _ => return None,
        }
        Some(())
    }

    fn pair(&mut self, op: Op, a: Reg, b: Reg) -> Option<(Value, u64)> {
        use Op::*;
        if matches!(
            op,
            Equal | NotEqual | Identical | NotIdentical | Less | LessEqual | Greater | GreaterEqual
        ) {
            for (known, other, swap) in [(a, b, false), (b, a, true)] {
                let hint = self.hints[known.index()];
                if !matches!(hint, BOOL | NULL) {
                    continue;
                }
                let value = self.require(known, hint);
                if matches!(op, Identical | NotIdentical) {
                    let v = self.get(other);
                    let defined = self.b.ins().icmp_imm_s(IntCC::NotEqual, v.tag, 0);
                    self.guard(defined);
                    let same = self.b.ins().icmp_imm_s(IntCC::Equal, v.tag, hint as i64);
                    let equal = self.b.ins().icmp(IntCC::Equal, value, v.bits);
                    let both = self.b.ins().band(same, equal);
                    let result =
                        self.b
                            .ins()
                            .icmp_imm_s(IntCC::Equal, both, i64::from(op == Identical));
                    return Some((self.b.ins().uextend(I64, result), BOOL));
                }
                // Null compared with a string tests emptiness, unlike bool.
                let truth = self.truth(other, hint == BOOL);
                let rhs = self.b.ins().uextend(I64, truth);
                let (x, y) = if swap { (rhs, value) } else { (value, rhs) };
                return self.binary(op, (x, INT), (y, INT));
            }
        }
        let x = self.number(a);
        let y = self.number(b);
        self.binary(op, x, y)
    }

    fn as_float(&mut self, (bits, tag): (Value, u64)) -> Value {
        if tag == FLOAT {
            self.b.ins().bitcast(F64, MemFlagsData::new(), bits)
        } else {
            self.b.ins().fcvt_from_sint(F64, bits)
        }
    }

    fn binary(&mut self, op: Op, left: (Value, u64), right: (Value, u64)) -> Option<(Value, u64)> {
        use Op::*;
        let cmp = match op {
            Equal | Identical => Some((IntCC::Equal, FloatCC::Equal)),
            NotEqual | NotIdentical => Some((IntCC::NotEqual, FloatCC::NotEqual)),
            Less => Some((IntCC::SignedLessThan, FloatCC::LessThan)),
            LessEqual => Some((IntCC::SignedLessThanOrEqual, FloatCC::LessThanOrEqual)),
            Greater => Some((IntCC::SignedGreaterThan, FloatCC::GreaterThan)),
            GreaterEqual => Some((IntCC::SignedGreaterThanOrEqual, FloatCC::GreaterThanOrEqual)),
            _ => None,
        };
        let (a, b) = (left.0, right.0);
        if left.1 == INT && right.1 == INT {
            if let Some((cc, _)) = cmp {
                let v = self.b.ins().icmp(cc, a, b);
                return Some((self.b.ins().uextend(I64, v), BOOL));
            }
            let v = match op {
                BitwiseAnd => self.b.ins().band(a, b),
                BitwiseOr => self.b.ins().bor(a, b),
                BitwiseXor => self.b.ins().bxor(a, b),
                Modulo => {
                    let ok = self.b.ins().icmp_imm_s(IntCC::NotEqual, b, 0);
                    self.guard(ok);
                    // Avoid the hardware MIN / -1 trap on every backend.
                    let ok = self.b.ins().icmp_imm_s(IntCC::NotEqual, b, -1);
                    self.guard(ok);
                    self.b.ins().srem(a, b)
                }
                Add | Subtract | Multiply => {
                    let (v, overflow) = match op {
                        Add => self.b.ins().sadd_overflow(a, b),
                        Subtract => self.b.ins().ssub_overflow(a, b),
                        _ => self.b.ins().smul_overflow(a, b),
                    };
                    let ok = self.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0);
                    self.guard(ok);
                    v
                }
                _ => return None,
            };
            return Some((v, INT));
        }
        let (a, b) = (self.as_float(left), self.as_float(right));
        if let Some((_, cc)) = cmp {
            if left.1 != right.1 && matches!(op, Identical | NotIdentical) {
                return Some((self.int(i64::from(op == NotIdentical)), BOOL));
            }
            let v = self.b.ins().fcmp(cc, a, b);
            return Some((self.b.ins().uextend(I64, v), BOOL));
        }
        let result = match op {
            Add => self.b.ins().fadd(a, b),
            Subtract => self.b.ins().fsub(a, b),
            Multiply => self.b.ins().fmul(a, b),
            Divide => {
                let zero = self.b.ins().f64const(0.0);
                let ok = self.b.ins().fcmp(FloatCC::OrderedNotEqual, b, zero);
                self.guard(ok);
                self.b.ins().fdiv(a, b)
            }
            _ => return None,
        };
        Some((
            self.b.ins().bitcast(I64, MemFlagsData::new(), result),
            FLOAT,
        ))
    }

    // Two-bit operations come from the verified live leaf. Keep all
    // arguments and the full budget intact until the last guard passes.
    fn fold(&mut self, fold: super::multi::Fold, input: Scalar) {
        let remaining = self.b.use_var(self.budget);
        let fits = self
            .b
            .ins()
            .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, 1);
        self.guard(fits);
        // An integer input describes an arithmetic body. Every other
        // input is the verified, staged argument of an identity leaf.
        let encoded = input.bits;
        let projected = self.b.create_block();
        let arithmetic = self.b.create_block();
        let finish = self.b.create_block();
        let counted = self
            .b
            .ins()
            .icmp_imm_s(IntCC::NotEqual, input.tag, INT as i64);
        self.b.ins().brif(counted, projected, &[], arithmetic, &[]);
        self.b.switch_to_block(projected);
        self.put(fold.dst, input, STRING);
        self.b.ins().jump(finish, &[]);
        self.b.switch_to_block(arithmetic);
        let mut acc = self.require(fold.args[0], INT);
        for (i, &arg) in fold.args[1..fold.count].iter().enumerate() {
            let x = self.require(arg, INT);
            let op = self.b.ins().ushr_imm_s(encoded, (2 * i) as i64);
            let subtract = self.b.ins().band_imm_s(op, 1);
            let multiply = self.b.ins().band_imm_s(op, 2);
            let (sum, add_over) = self.b.ins().sadd_overflow(acc, x);
            let (diff, sub_over) = self.b.ins().ssub_overflow(acc, x);
            let (product, mul_over) = self.b.ins().smul_overflow(acc, x);
            let linear = self.b.ins().select(subtract, diff, sum);
            let over = self.b.ins().select(subtract, sub_over, add_over);
            let over = self.b.ins().select(multiply, mul_over, over);
            let ok = self.b.ins().icmp_imm_s(IntCC::Equal, over, 0);
            self.guard(ok);
            acc = self.b.ins().select(multiply, product, linear);
        }
        self.set(fold.dst, INT, acc);
        self.b.ins().jump(finish, &[]);
        self.b.switch_to_block(finish);
        let remaining = self.b.ins().iadd_imm_s(remaining, -1);
        self.b.def_var(self.budget, remaining);
        for i in indices(fold.moved) {
            self.literal(Reg(i as u16), UNDEF, 0);
        }
    }

    fn increment(&mut self, local: Reg, delta: i64) -> (Value, Value) {
        let old = self.require(local, INT);
        let step = self.int(delta);
        let (new, overflow) = self.b.ins().sadd_overflow(old, step);
        let ok = self.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0);
        self.guard(ok);
        self.set(local, INT, new);
        (old, new)
    }

    fn branch(
        &mut self,
        condition: Option<Value>,
        target: Target,
        start: usize,
        blocks: &[Block],
        next: Block,
    ) {
        if let Some(c) = condition {
            let taken = self.b.create_block();
            self.b.ins().brif(c, taken, &[], next, &[]);
            self.b.switch_to_block(taken);
        }
        let to = target.index();
        if to <= self.ip {
            let remaining = self.b.use_var(self.budget);
            let remaining = self.b.ins().iadd_imm_s(remaining, -1);
            self.b.def_var(self.budget, remaining);
            let resume = self.int(to as i64);
            let more = self.b.create_block();
            if self.round_calls == 0 {
                self.b
                    .ins()
                    .brif(remaining, more, &[], self.exit, &[resume.into()]);
            } else {
                // Without enough left for the calls of another round, the
                // slice ends here. Halfway through a round nothing would lead
                // back into this region, and the next slice would run in the
                // interpreter or in Tier 2.
                let enough = self.b.ins().icmp_imm_s(
                    IntCC::UnsignedGreaterThan,
                    remaining,
                    self.round_calls,
                );
                let spent = self.b.create_block();
                self.b.ins().brif(enough, more, &[], spent, &[]);
                self.b.switch_to_block(spent);
                let none = self.int(0);
                self.b.def_var(self.budget, none);
                self.b.ins().jump(self.exit, &[resume.into()]);
            }
            self.b.switch_to_block(more);
        }
        if let Some(&block) = to.checked_sub(start).and_then(|i| blocks.get(i)) {
            self.b.ins().jump(block, &[]);
        } else {
            self.leave(to);
        }
    }
}

/// Overflow on the unselected operation must not force a side exit.
pub(super) fn method_arithmetic(
    b: &mut FunctionBuilder<'_>,
    lhs: Value,
    encoded: Value,
) -> (Value, Value) {
    let mul = b.ins().band_imm_s(encoded, 1);
    let rhs = b.ins().sshr_imm_s(encoded, 1);
    let (sum, add_over) = b.ins().sadd_overflow(lhs, rhs);
    let (product, mul_over) = b.ins().smul_overflow(lhs, rhs);
    let value = b.ins().select(mul, product, sum);
    let overflow = b.ins().select(mul, mul_over, add_over);
    (value, overflow)
}

pub(super) fn emit(
    func: &mut Function,
    config: TargetFrontendConfig,
    plan: &Plan<'_>,
    window: &Window,
    helper: Option<FuncRef>,
    calls: &[FuncRef],
    rejected: &mut usize,
) -> Option<()> {
    let (method_leaf, calls) = if plan.needs_method_leaf() {
        let (leaf, direct) = calls.split_last()?;
        (Some(*leaf), direct)
    } else {
        (None, calls)
    };
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(func, &mut context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [ptr, limit, slots] = *b.block_params(entry).first_chunk::<3>()?;
    let exit = b.create_block();
    b.append_block_param(exit, I64);
    let budget = b.declare_var(I64);
    b.def_var(budget, limit);
    let mut l = Lower {
        b,
        vars: [None; REGS],
        hints: window.tags,
        budget,
        round_calls: plan.layout.round_calls.into(),
        exit,
        ip: plan.start,
        helper,
        slots,
    };
    for i in indices(plan.layout.reads | plan.layout.writes) {
        l.vars[i] = Some(Pair {
            tag: l.b.declare_var(I64),
            bits: l.b.declare_var(I64),
        });
        let v = l.load(ptr, i);
        l.put(Reg(i as u16), v, window.tags[i]);
    }
    let inputs: Vec<_> = (0..plan.layout.inputs.len())
        .map(|i| l.load(ptr, REGS + i))
        .collect();
    let counter = if plan
        .layout
        .method
        .is_some_and(|(_, method)| matches!(method.kind, super::MethodKind::Counter { .. }))
    {
        let v = l.b.declare_var(I64);
        l.b.def_var(v, inputs.first()?.bits);
        Some(v)
    } else {
        None
    };
    let mut input = 0;
    let mut call_index = 0;
    let blocks: Vec<_> = (0..=plan.ops.len()).map(|_| l.b.create_block()).collect();
    l.b.ins().jump(blocks[0], &[]);
    for (offset, &op) in plan.ops.iter().enumerate() {
        l.ip = plan.start + offset;
        *rejected = l.ip;
        l.b.switch_to_block(blocks[offset]);
        let next = blocks[offset + 1];
        if offset == 0
            && let Some(lookup) = plan.layout.lookup
        {
            match lookup {
                super::lookup::Lookup::Default { dst, fallback, .. } => {
                    let hit =
                        l.b.ins()
                            .icmp_imm_s(IntCC::NotEqual, inputs[0].tag, UNDEF as i64);
                    l.put(dst, inputs[0], UNDEF);
                    l.put(fallback, inputs[1], UNDEF);
                    let yes = l.int(plan.ops.len() as i64);
                    let no = l.int(plan.ops.len() as i64 + 1);
                    let ip = l.b.ins().select(hit, yes, no);
                    l.b.ins().jump(l.exit, &[ip.into()]);
                }
                super::lookup::Lookup::EmptyLoop { local } => {
                    let absent =
                        l.b.ins()
                            .icmp_imm_s(IntCC::Equal, inputs[0].tag, NULL as i64);
                    l.guard(absent);
                    l.put(local, inputs[1], UNDEF);
                    l.leave(plan.ops.len());
                }
            }
            continue;
        }
        if offset == 0
            && let Some(batch) = plan.layout.append
        {
            l.append(plan.ops, batch)?;
            continue;
        }
        if offset == 0
            && let Some(expr) = plan.layout.expression
        {
            l.expression(expr, &inputs, plan.layout.method.is_some());
            l.b.ins().jump(next, &[]);
            continue;
        }
        if offset == 0
            && let Some(projection) = plan.layout.projection
        {
            let remaining = l.b.use_var(l.budget);
            let fits =
                l.b.ins()
                    .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, projection.cost());
            l.guard(fits);
            let source = l.load(ptr, REGS);
            let op = l.load(ptr, REGS + 1);
            let call =
                l.b.ins()
                    .call(method_leaf?, &[source.bits, source.tag, op.tag, op.bits]);
            let [bits, tag] = *l.b.inst_results(call).first_chunk::<2>()?;
            let ok = l.b.ins().icmp_imm_s(IntCC::NotEqual, tag, UNDEF as i64);
            l.guard(ok);
            l.put(projection.dst, Pair { tag, bits }, window.tags[REGS]);
            let remaining = l.b.ins().iadd_imm_s(remaining, -projection.cost());
            l.b.def_var(l.budget, remaining);
            l.b.ins().jump(next, &[]);
            continue;
        }
        if offset == 0
            && let Some(fold) = plan.layout.fold
        {
            l.fold(fold, inputs[0]);
            l.b.ins().jump(next, &[]);
            continue;
        }
        let mut branch = None;
        let op = if plan.skipped & (1 << offset) != 0 {
            I::Nop
        } else {
            op
        };
        match op {
            I::Nop => {}
            I::ReceiveDefault { param, passed } => {
                let tag = l.get(param).tag;
                let present = l.b.ins().icmp_imm_s(IntCC::NotEqual, tag, UNDEF as i64);
                branch = Some((Some(present), passed));
            }
            I::IssetLocal { dst, local } => {
                let tag = l.get(local).tag;
                let set =
                    l.b.ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, tag, NULL as i64);
                let value = l.b.ins().uextend(I64, set);
                l.set(dst, BOOL, value);
            }
            I::IterNext { value, end, .. } | I::IterNextKeyed { value, end, .. } => {
                let element = l.load(ptr, REGS);
                let present =
                    l.b.ins()
                        .icmp_imm_s(IntCC::NotEqual, element.tag, UNDEF as i64);
                let write = l.b.create_block();
                let done = l.int(end.index() as i64);
                l.b.ins().brif(present, write, &[], l.exit, &[done.into()]);
                l.b.switch_to_block(write);
                if let I::IterNextKeyed { key, .. } = op {
                    let k = l.load(ptr, REGS + 1);
                    let valid = l.b.ins().icmp_imm_s(IntCC::NotEqual, k.tag, UNDEF as i64);
                    l.guard(valid);
                    l.put(key, k, window.tags[REGS + 1]);
                }
                l.put(value, element, window.tags[REGS]);
            }
            I::IterStart { src, .. } => {
                let bits = l.require(src, super::ARRAY);
                let len = l.b.ins().ushr_imm_s(bits, super::LENGTH_SHIFT as i64);
                let end = plan.layout.empty_end?;
                let resume = l.int(super::EFFECT as i64);
                let done = l.int(end as i64);
                let to = l.b.ins().select(len, resume, done);
                l.b.ins().jump(l.exit, &[to.into()]);
                continue;
            }
            I::InitStaticCall { .. } | I::InitMethodCall { .. }
                if plan.input_mask & (1 << offset) != 0 =>
            {
                let call = super::methods::scalar_call(&plan.ops[offset..])?;
                let remaining = l.b.use_var(l.budget);
                let fits =
                    l.b.ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, 1);
                l.guard(fits);
                let supplied = inputs[input].bits;
                input += 1;
                let result = if let Some(arg) = call.arg {
                    let mut lhs = l.require(arg, INT);
                    if let Some((op, n)) = call.calculation {
                        let rhs = l.int(n.into());
                        (lhs, _) = l.binary(op, (lhs, INT), (rhs, INT))?;
                    }
                    let inst = l.b.ins().call(method_leaf?, &[lhs, supplied]);
                    let [value, overflow] = *l.b.inst_results(inst).first_chunk::<2>()?;
                    let ok = l.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0);
                    l.guard(ok);
                    value
                } else {
                    supplied
                };
                l.set(call.dst, INT, result);
                let remaining = l.b.ins().iadd_imm_s(remaining, -1);
                l.b.def_var(l.budget, remaining);
            }
            I::NewArray { dst, .. } => {
                // Initialization must not release an existing owner.
                l.require(dst, UNDEF);
                l.leave(super::EFFECT);
                continue;
            }
            I::New { .. }
            | I::InitCall { .. }
            | I::InitStaticCall { .. }
            | I::InitMethodCall { .. } => {
                if let I::InitMethodCall { receiver, .. } = op {
                    l.require(receiver, super::OBJECT);
                }
                l.require_defined(plan.layout.arguments);
                let remaining = l.b.use_var(l.budget);
                let fits =
                    l.b.ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, 1);
                l.guard(fits);
                l.leave(super::EFFECT);
                continue;
            }
            I::GuardBuiltin { call, .. } => {
                let binding = inputs[input];
                input += 1;
                // An unseen non-entry guard may be on an untaken edge.
                // Return to the guard itself for first-use resolution.
                let known = l.b.ins().icmp_imm_s(IntCC::Equal, binding.tag, BOOL as i64);
                l.guard(known);
                let slow = l.int(call.index() as i64);
                l.b.ins()
                    .brif(binding.bits, next, &[], l.exit, &[slow.into()]);
                continue;
            }
            I::BuiltinUnary { op, dst, src } | I::NamespacedBuiltin { op, dst, src } => {
                l.builtin(op, src, dst)?
            }
            I::AssignProp { .. } | I::AssignPath { .. } => {
                if let I::AssignProp {
                    is_this: false,
                    object,
                    ..
                } = op
                {
                    l.require(object, super::OBJECT);
                }
                // Only this edge requests the VM store. A jump beyond it
                // exits at the actual target without touching the property.
                l.require_defined(plan.layout.arguments);
                l.leave(super::EFFECT);
                continue;
            }
            I::Move { dst, .. }
            | I::CallNativeDirect { dst, .. }
            | I::FetchIndex { dst, .. }
            | I::Fetch { dst, .. }
            | I::IssetPath { dst, .. }
                if plan.input_mask & (1 << offset) != 0 =>
            {
                l.put(dst, inputs[input], window.tags[REGS + input]);
                input += 1;
            }
            I::LoadInt { dst, value } => l.literal(dst, INT, value.into()),
            I::LoadNull { dst } => l.literal(dst, NULL, 0),
            I::LoadBool { dst, value } => l.literal(dst, BOOL, value.into()),
            I::FetchNamedClassConstant { dst, .. }
            | I::FetchClassConstant { dst, .. }
            | I::InstanceOf { dst, .. }
            | I::LoadConst { dst, .. }
            | I::AssignConst { local: dst, .. }
            | I::FetchThis { dst }
            | I::FetchProp { dst, .. } => {
                l.put(dst, inputs[input], window.tags[REGS + input]);
                input += 1;
            }
            I::CallMethod { dst, .. } => {
                // Charge every elided frame. Leave the entire call intact
                // when a work handoff could fall inside the expression.
                let kind = plan.layout.method?.1.kind;
                let cost = match kind {
                    super::MethodKind::Constant { calls } => i64::from(calls),
                    _ => 1,
                };
                let remaining = l.b.use_var(l.budget);
                let fits =
                    l.b.ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, cost);
                l.guard(fits);
                match kind {
                    super::MethodKind::Getter
                    | super::MethodKind::Isset { .. }
                    | super::MethodKind::Constant { .. } => {
                        l.put(dst, inputs[input], window.tags[REGS + input]);
                        input += 1;
                    }
                    super::MethodKind::Counter { delta, .. } => {
                        let old = l.b.use_var(counter?);
                        let step = l.int(delta.into());
                        let (value, INT) = l.binary(Op::Add, (old, INT), (step, INT))? else {
                            return None;
                        };
                        // Overflow exits at the call with the old value.
                        l.b.def_var(counter?, value);
                        l.set(dst, INT, value);
                        input += 1;
                    }
                    super::MethodKind::GuardedArithmetic { arg } => {
                        let lhs = l.require(arg, INT);
                        let encoded = inputs[input].bits;
                        input += 1;
                        let (value, overflow) = method_arithmetic(&mut l.b, lhs, encoded);
                        let ok = l.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0);
                        l.guard(ok);
                        l.set(dst, INT, value);
                    }
                    super::MethodKind::Arithmetic { arg, op, rhs } => {
                        let lhs = l.require(arg, INT);
                        let rhs = l.int(rhs.into());
                        let (value, INT) = l.binary(op, (lhs, INT), (rhs, INT))? else {
                            return None;
                        };
                        l.set(dst, INT, value);
                    }
                }
                let remaining = l.b.ins().iadd_imm_s(remaining, -cost);
                l.b.def_var(l.budget, remaining);
            }
            I::CallDirect {
                args, dst, by_copy, ..
            } => {
                let depth = i64::from(plan.layout.calls[call_index].1.depth);
                let remaining = l.b.use_var(l.budget);
                let fits =
                    l.b.ins()
                        .icmp_imm_s(IntCC::UnsignedGreaterThan, remaining, depth);
                l.guard(fits);
                let arg = l.require(args, INT);
                let call = l.b.ins().call(calls[call_index], &[arg]);
                call_index += 1;
                let [value, overflow] = *l.b.inst_results(call).first_chunk::<2>()?;
                let ok = l.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0);
                l.guard(ok);
                let remaining = l.b.ins().iadd_imm_s(remaining, -depth);
                l.b.def_var(l.budget, remaining);
                if !by_copy {
                    l.literal(args, UNDEF, 0)
                }
                l.set(dst, INT, value);
            }
            I::FetchIndex {
                dst, base, index, ..
            } => {
                let key = l.require(index, INT);
                let reg = l.int(base.0.into());
                let call = l.b.ins().call(l.helper?, &[l.slots, reg, key]);
                let value = l.b.inst_results(call)[0];
                let ok = l.b.ins().icmp_imm_s(IntCC::NotEqual, value, i64::MIN);
                l.guard(ok);
                l.set(dst, INT, value);
            }
            I::Clear { reg } => l.literal(reg, UNDEF, 0),
            I::ClearSet { registers } => {
                for r in registers.iter() {
                    l.literal(r, UNDEF, 0)
                }
            }
            I::Move { dst, src }
            | I::Assign { local: dst, src }
            | I::AssignTake { local: dst, src } => {
                let v = l.get(src);
                let defined = l.b.ins().icmp_imm_s(IntCC::UnsignedGreaterThan, v.tag, 0);
                l.guard(defined);
                if !plan.layout.return_only {
                    let scalar =
                        l.b.ins()
                            .icmp_imm_s(IntCC::UnsignedLessThanOrEqual, v.tag, FLOAT as i64);
                    l.guard(scalar);
                }
                l.put(dst, v, l.hints[src.index()]);
                if matches!(op, I::AssignTake { .. }) {
                    l.literal(src, UNDEF, 0)
                }
            }
            I::Binary { op, dst, lhs, rhs } => {
                let (v, tag) = l.pair(op, lhs, rhs)?;
                l.set(dst, tag, v);
            }
            I::BinaryInt { op, dst, lhs, rhs } => {
                let x = l.number(lhs);
                let y = l.int(rhs.into());
                let (v, tag) = l.binary(op, x, (y, INT))?;
                l.set(dst, tag, v);
            }
            I::AssignOp { op, local, src } | I::AssignOpTake { op, local, src } => {
                let (a, b) = (l.number(local), l.number(src));
                let (v, tag) = l.binary(op, a, b)?;
                l.set(local, tag, v);
                if matches!(plan.ops[offset], I::AssignOpTake { .. }) {
                    l.literal(src, UNDEF, 0)
                }
            }
            I::IncDecLocal { dst, local, mode } => {
                let inc = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
                let (old, new) = l.increment(local, if inc { 1 } else { -1 });
                let post = matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement);
                l.set(dst, INT, if post { old } else { new });
            }
            I::IncLocalJump {
                local,
                delta,
                target,
            } => {
                l.increment(local, delta.into());
                branch = Some((None, target));
            }
            I::Jump { target } => branch = Some((None, target)),
            I::InstanceOfBranch { target, .. } | I::InstanceOfBranchIf { target, .. } => {
                let answer = inputs[input];
                input += 1;
                let when = matches!(op, I::InstanceOfBranchIf { .. });
                let take =
                    l.b.ins()
                        .icmp_imm_s(IntCC::Equal, answer.bits, i64::from(when));
                branch = Some((Some(take), target));
            }
            I::JumpIf { condition, target } | I::JumpIfNot { condition, target } => {
                let truth = l.truth(condition, true);
                let when = matches!(op, I::JumpIf { .. });
                let take = l.b.ins().icmp_imm_s(IntCC::Equal, truth, i64::from(when));
                branch = Some((Some(take), target));
            }
            I::JumpIfNull {
                value,
                target,
                quiet,
            }
            | I::JumpIfNotNull {
                value,
                target,
                quiet,
            } => {
                let tag = l.get(value).tag;
                if !quiet {
                    let ok = l.b.ins().icmp_imm_s(IntCC::NotEqual, tag, 0);
                    l.guard(ok)
                }
                let cc = if matches!(op, I::JumpIfNull { .. }) {
                    IntCC::UnsignedLessThanOrEqual
                } else {
                    IntCC::UnsignedGreaterThan
                };
                branch = Some((Some(l.b.ins().icmp_imm_s(cc, tag, NULL as i64)), target));
            }
            I::BinaryBranch {
                op: cmp,
                lhs,
                target,
                ..
            }
            | I::BinaryBranchIf {
                op: cmp,
                lhs,
                target,
                ..
            }
            | I::BinaryIntBranch {
                op: cmp,
                lhs,
                target,
                ..
            }
            | I::BinaryIntBranchIf {
                op: cmp,
                lhs,
                target,
                ..
            } => {
                let (v, BOOL) = (match op {
                    I::BinaryBranch { rhs, .. } | I::BinaryBranchIf { rhs, .. } => {
                        l.pair(cmp, lhs, rhs)?
                    }
                    I::BinaryIntBranch { rhs, .. } | I::BinaryIntBranchIf { rhs, .. } => {
                        let x = l.number(lhs);
                        let y = l.int(rhs.into());
                        l.binary(cmp, x, (y, INT))?
                    }
                    _ => unreachable!(),
                }) else {
                    return None;
                };
                let when = matches!(op, I::BinaryBranchIf { .. } | I::BinaryIntBranchIf { .. });
                let c = l.b.ins().icmp_imm_s(IntCC::Equal, v, i64::from(when));
                branch = Some((Some(c), target));
            }
            _ => return None,
        }
        if let Some((c, target)) = branch {
            l.branch(c, target, plan.start, &blocks, next);
        } else {
            l.b.ins().jump(next, &[]);
        }
    }
    l.b.switch_to_block(blocks[plan.ops.len()]);
    l.leave(plan.start + plan.ops.len());
    l.b.switch_to_block(exit);
    let ip = l.b.block_params(exit)[0];
    for i in indices(plan.layout.writes) {
        let v = l.get(Reg(i as u16));
        let at = slot(i);
        l.b.ins().store(MemFlagsData::new(), v.tag, ptr, at.tag);
        l.b.ins().store(MemFlagsData::new(), v.bits, ptr, at.bits);
    }
    if let Some(counter) = counter {
        let last = l.b.use_var(counter);
        l.b.ins()
            .store(MemFlagsData::new(), last, ptr, slot(REGS).bits);
    }
    let remaining = l.b.use_var(budget);
    let high = l.b.ins().ishl_imm_s(remaining, 32);
    let result = l.b.ins().bor(high, ip);
    l.b.ins().return_(&[result]);
    l.b.seal_all_blocks();
    l.b.finalize(config);
    Some(())
}
