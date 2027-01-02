//! Fuse a counted sequence of integer appends. Native code computes the
//! exact scalar exit state. The VM still owns the array and commits the
//! batch before publishing either the counter or the increment result.

use super::{BinaryOp, Exit, I, INT, Layout, Plan, Reg, Shared, Value, bit};
use phera_bytecode::IncDec;

#[derive(Clone, Copy)]
pub(super) struct Append {
    pub array: Reg,
    pub counter: Reg,
    pub map: Option<(BinaryOp, i32, Reg)>,
}

pub(super) fn plan(code: &[I], start: usize) -> Option<Plan<'_>> {
    let at = start + usize::from(matches!(code.get(start), Some(I::BinaryInt { .. })));
    let [
        I::AppendLocal { local: array, src },
        I::IncDecLocal {
            mode: IncDec::PreIncrement | IncDec::PostIncrement,
            dst,
            local,
        },
        branch,
        ..,
    ] = code.get(at..)?
    else {
        return None;
    };
    if array == local || array == dst || dst == local || at + 3 >= code.len() {
        return None;
    }
    let (map, temp) = match code[start] {
        I::AppendLocal { .. } if src == local => (None, 0),
        I::BinaryInt {
            op: op @ (BinaryOp::Add | BinaryOp::Subtract | BinaryOp::Multiply),
            dst: tmp,
            lhs,
            rhs,
        } if tmp == *src && lhs == *local && ![*array, *local, *dst].contains(&tmp) => {
            (Some((op, rhs, tmp)), bit(tmp)?)
        }
        _ => return None,
    };
    let bound = match *branch {
        I::BinaryIntBranchIf {
            op: BinaryOp::Less,
            lhs,
            target,
            ..
        } if lhs == *local && target.index() == start => 0,
        I::BinaryBranchIf {
            op: BinaryOp::Less,
            lhs,
            rhs,
            target,
        } if lhs == *local
            && target.index() == start
            && ![*array, *local, *dst, *src].contains(&rhs) =>
        {
            bit(rhs)?
        }
        _ => return None,
    };
    Some(Plan {
        start,
        ops: &code[start..at + 3],
        skipped: if at == start { 0b110 } else { 0b1110 },
        input_mask: 0,
        loops: true,
        layout: Layout {
            reads: bit(*array)? | bit(*local)? | bound,
            writes: bit(*dst)? | bit(*local)? | temp,
            append: Some(Append {
                array: *array,
                counter: *local,
                map,
            }),
            ..Layout::default()
        },
    })
}

impl Exit {
    /// Array and induction variable of a pending batch, if any.
    pub fn append_slots(&self) -> Option<(Reg, Reg)> {
        let append = self.append?;
        Some((append.array, append.counter))
    }

    /// A successful AppendLocal exit has computed the exclusive end. Refuse
    /// aliases, non-integer counters and a potentially saturated next key
    /// before the first write. Once started, the range cannot call PHP or
    /// fail midway. PhpArray::push keeps cursor and memory accounting intact.
    #[inline(never)]
    pub fn append_range(&mut self, array: &mut Value, first: i64) -> Option<()> {
        let Append { counter, map, .. } = self.append?;
        let Value::Array(owner) = array else {
            return None;
        };
        let array = Shared::get_mut(owner)?;
        if *self.window.tags.get(counter.index())? != INT {
            return None;
        }
        let end = self.window.bits[counter.index()] as i64;
        let count = end.checked_sub(first)?;
        if count <= 0 || count as u64 > self.work as u64 + 1 {
            return None;
        }
        array.next_free_index().unwrap_or(0).checked_add(count)?;
        let (mut value, stride) = match map {
            None => (first, 1),
            Some((BinaryOp::Add, rhs, _)) => (first.checked_add(rhs.into())?, 1),
            Some((BinaryOp::Subtract, rhs, _)) => (first.checked_sub(rhs.into())?, 1),
            Some((BinaryOp::Multiply, rhs, _)) => (first.checked_mul(rhs.into())?, i64::from(rhs)),
            _ => return None,
        };
        // Both extrema passed checked arithmetic in native code. Only
        // the unused successor of the final element can wrap.
        for _ in 0..count {
            array
                .push(Value::Int(value))
                .expect("append key below PHP_INT_MAX");
            value = value.wrapping_add(stride);
        }
        self.append = None;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Code, native::Native};
    use phera_bytecode::Target;
    use phera_value::{ArrayKey, PhpArray};

    fn code(mode: IncDec, rhs: Reg) -> Code {
        vec![
            I::AppendLocal {
                local: Reg(0),
                src: Reg(1),
            },
            I::IncDecLocal {
                mode,
                dst: Reg(2),
                local: Reg(1),
            },
            I::BinaryBranchIf {
                op: BinaryOp::Less,
                lhs: Reg(1),
                rhs,
                target: Target(0),
            },
            I::ReturnNull,
        ]
        .into()
    }

    fn run(mode: IncDec, first: i64, bound: Value, budget: usize) -> Exit {
        execute(code(mode, Reg(3)), first, bound, budget)
    }

    fn execute(ops: Code, first: i64, bound: Value, budget: usize) -> Exit {
        let p = Plan::new(&ops, 0).unwrap();
        let slots = [
            Some(Value::Array(PhpArray::new().into())),
            Some(Value::Int(first)),
            None,
            Some(bound),
            None,
        ];
        let mut window = p.layout.load(&slots, &[], &|_| None).unwrap();
        let native = Native::compile(&p, &window).unwrap();
        let result = native.invoke(&mut window, budget as u64, &slots);
        Exit {
            left: None,
            pending_loop: None,
            predicate: false,
            counter: None,
            append: p.layout.append,
            cursor: None,
            effect: false,
            trace: false,
            ip: result as u32 as usize,
            work: budget - (result >> 32) as usize,
            writes: p.layout.writes,
            window,
        }
    }

    #[test]
    fn exact_batch_boundaries_and_increment_results() {
        let mut a = Value::Array(PhpArray::new().into());
        let mut post = run(IncDec::PostIncrement, -2, Value::Int(3), 3);
        assert_eq!((post.ip, post.work), (0, 3));
        assert_eq!(post.window.bits[1..3], [1, 0]);
        post.append_range(&mut a, -2).unwrap();
        assert!(post.append_range(&mut a, -2).is_none());
        let mut pre = run(IncDec::PreIncrement, 1, Value::Int(3), 2);
        assert_eq!((pre.ip, pre.work), (3, 1));
        assert_eq!(pre.window.bits[1..3], [3, 3]);
        pre.append_range(&mut a, 1).unwrap();
        let Value::Array(array) = a else {
            unreachable!()
        };
        assert_eq!(array.len(), 5);
        for (index, n) in (-2..3).enumerate() {
            assert!(matches!(array.value_at(index), Some(Value::Int(i)) if *i == n));
        }
        let last = run(IncDec::PostIncrement, 7, Value::Int(1), 1);
        assert_eq!((last.ip, last.work, last.window.bits[1]), (3, 0, 8));
        let wide = run(IncDec::PostIncrement, i64::MIN, Value::Int(i64::MAX), 3);
        assert_eq!(
            (wide.ip, wide.work, wide.window.bits[1] as i64),
            (0, 3, i64::MIN + 3)
        );
    }

    #[test]
    fn affine_appends_guard_both_extrema_before_writing() {
        let ops = |op, rhs| {
            let code = code(IncDec::PostIncrement, Reg(3));
            let mut ops = vec![
                I::BinaryInt {
                    op,
                    dst: Reg(4),
                    lhs: Reg(1),
                    rhs,
                },
                I::AppendLocal {
                    local: Reg(0),
                    src: Reg(4),
                },
            ];
            ops.extend_from_slice(&code[1..]);
            Code::from(ops)
        };
        for (op, rhs, values) in [
            (BinaryOp::Add, 2, [1, 2, 3]),
            (BinaryOp::Subtract, 1, [-2, -1, 0]),
            (BinaryOp::Multiply, -3, [3, 0, -3]),
        ] {
            let mut exit = execute(ops(op, rhs), -1, Value::Int(2), 8);
            assert_eq!(
                (exit.ip, exit.work, exit.window.bits[4] as i64),
                (4, 2, values[2])
            );
            let mut a = Value::Array(PhpArray::new().into());
            exit.append_range(&mut a, -1).unwrap();
            let Value::Array(a) = a else { unreachable!() };
            for (index, n) in values.into_iter().enumerate() {
                assert!(matches!(a.value_at(index), Some(Value::Int(i)) if *i == n));
            }
        }
        for start in [i64::MIN / 2 - 1, i64::MAX / 2 - 1] {
            let exit = execute(ops(BinaryOp::Multiply, 2), start, Value::Int(start + 3), 8);
            assert_eq!(
                (exit.ip, exit.work, exit.window.bits[1] as i64),
                (0, 0, start)
            );
            assert_eq!(exit.window.tags[4], crate::UNDEF);
        }
    }

    #[test]
    fn decline_before_any_write() {
        for bound in [Reg(0), Reg(1), Reg(2), Reg(32)] {
            assert!(Plan::new(&code(IncDec::PostIncrement, bound), 0).is_none());
        }
        for (start, bound) in [(i64::MAX, Value::Int(0)), (1, Value::Float(3.0))] {
            let exit = run(IncDec::PostIncrement, start, bound, 8);
            assert_eq!(
                (exit.ip, exit.work, exit.window.bits[1] as i64),
                (0, 0, start)
            );
        }
        let mut exit = run(IncDec::PreIncrement, 1, Value::Int(8), 3);
        let mut shared = Value::Array(PhpArray::new().into());
        let alias = shared.duplicate();
        assert!(exit.append_range(&mut shared, 1).is_none());
        assert!(matches!(alias, Value::Array(a) if a.is_empty()));
        let mut saturated =
            Value::Array(PhpArray::from_iter([(ArrayKey::Int(i64::MAX - 2), Value::Null)]).into());
        assert!(exit.append_range(&mut saturated, 1).is_none());
        assert!(matches!(saturated, Value::Array(a) if a.len() == 1));
    }
}
