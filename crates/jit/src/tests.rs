use super::*;
use phera_bytecode::{BinaryOp as Op, ConstId, PathId, Target};
use phera_value::PhpArray;

fn execute(
    ops: Vec<I>,
    slots: &mut [Option<Value>],
    constants: &[Value],
    budget: usize,
) -> (usize, usize) {
    let code = Code::from(ops);
    let plan = Plan::new(&code, 0).unwrap();
    let mut w = plan.layout.load(slots, constants, &|_| None).unwrap();
    let native = native::Native::compile(&plan, &w).unwrap();
    let result = native.invoke(&mut w, budget as u64, slots);
    for r in indices(plan.layout.writes) {
        slots[r] = w.value(r)
    }
    (result as u32 as usize, budget - (result >> 32) as usize)
}

#[test]
fn exact_guard_and_budget_exits() {
    let ops = vec![
        I::BinaryInt {
            op: Op::Add,
            dst: Reg(0),
            lhs: Reg(0),
            rhs: 1,
        },
        I::BinaryInt {
            op: Op::Multiply,
            dst: Reg(1),
            lhs: Reg(1),
            rhs: 2,
        },
        I::Jump { target: Target(0) },
        I::ReturnNull,
    ];
    let mut slots = [Some(Value::Int(10)), Some(Value::Int(1))];
    assert_eq!(execute(ops.clone(), &mut slots, &[], 3), (0, 3));
    assert!(matches!(slots, [Some(Value::Int(13)), Some(Value::Int(8))]));
    slots[1] = Some(Value::Int(i64::MAX));
    assert_eq!(execute(ops.clone(), &mut slots, &[], 3), (1, 0));
    assert!(matches!(
        slots,
        [Some(Value::Int(14)), Some(Value::Int(i64::MAX))]
    ));
    slots[1] = None;
    assert_eq!(execute(ops, &mut slots, &[], 3), (1, 0));
    assert!(matches!(slots, [Some(Value::Int(15)), None]));
}

#[test]
fn read_only_array_and_failing_index() {
    let mut slots = [
        Some(Value::Array(
            PhpArray::from_values([Value::Int(17)], 1).into(),
        )),
        Some(Value::Int(0)),
        None,
        None,
    ];
    let ops = vec![
        I::BuiltinUnary {
            dst: Reg(3),
            src: Reg(0),
            op: BuiltinUnary::Count,
        },
        I::FetchIndex {
            dst: Reg(2),
            base: Reg(0),
            index: Reg(1),
            path: PathId(0),
            mode: FetchMode::Read,
        },
        I::IncLocalJump {
            local: Reg(1),
            delta: 1,
            target: Target(0),
        },
        I::ReturnNull,
    ];
    assert_eq!(execute(ops, &mut slots, &[], 12), (1, 1));
    assert!(matches!(
        slots,
        [
            _,
            Some(Value::Int(1)),
            Some(Value::Int(17)),
            Some(Value::Int(1))
        ]
    ));
}

#[test]
fn branches_constants_clears_and_float_arithmetic() {
    let ops = vec![
        I::LoadConst {
            dst: Reg(1),
            constant: ConstId(0),
        },
        I::AssignOpTake {
            op: Op::Add,
            local: Reg(0),
            src: Reg(1),
        },
        I::BinaryInt {
            op: Op::Less,
            dst: Reg(2),
            lhs: Reg(0),
            rhs: 4,
        },
        I::JumpIf {
            condition: Reg(2),
            target: Target(0),
        },
        I::ReturnNull,
    ];
    let mut slots = [Some(Value::Float(1.0)), None, None];
    assert_eq!(execute(ops, &mut slots, &[Value::Float(0.5)], 19), (4, 5));
    assert!(
        matches!(slots,[Some(Value::Double(v)),None,Some(Value::Boolean(flag))] if v.get()==4.0 && !flag.get())
    );
}

#[test]
fn invalid_offsets_and_heap_overwrites_decline() {
    for op in [
        I::LoadNull { dst: Reg(32) },
        I::Jump {
            target: Target(u32::MAX),
        },
    ] {
        assert!(
            Plan::new(
                &vec![op, I::Jump { target: Target(0) }, I::ReturnNull].into(),
                0
            )
            .is_none()
        );
    }
    let code = vec![
        I::LoadNull { dst: Reg(0) },
        I::Jump { target: Target(0) },
        I::ReturnNull,
    ]
    .into();
    let layout = Plan::new(&code, 0).unwrap().layout;
    let reference = Value::Reference(std::rc::Rc::new(RefCell::new(Value::Int(1))));
    assert!(layout.load(&[Some(reference)], &[], &|_| None).is_none());
    assert!(layout.load(&[], &[], &|_| None).is_none());
}

#[test]
fn native_forwarders_guard_the_whole_call_before_moving_the_argument() {
    let code = vec![
        I::CallDirect {
            function: FunctionId(1),
            args: Reg(0),
            count: 1,
            dst: Reg(1),
            result: CallResult::Used,
            by_copy: false,
        },
        I::Jump { target: Target(0) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::resolve(&code, 0, &|_| {
        Some(Leaf {
            op: Op::Multiply,
            rhs: 2,
            depth: 3,
        })
    })
    .unwrap();
    let load = |n| {
        plan.layout
            .load(&[Some(Value::Int(n)), None], &[], &|_| None)
            .unwrap()
    };
    let mut w = load(9);
    let native = native::Native::compile(&plan, &w).unwrap();
    let result = native.invoke(&mut w, 4, &[]);
    assert_eq!(result, 0);
    assert!(matches!(
        (w.value(0), w.value(1)),
        (None, Some(Value::Int(18)))
    ));
    for (n, budget) in [(i64::MAX, 9), (3, 3)] {
        let mut w = load(n);
        assert_eq!(native.invoke(&mut w, budget, &[]), budget << 32);
        assert!(matches!((w.value(0),w.value(1)),(Some(Value::Int(arg)),None) if arg==n));
    }
}
