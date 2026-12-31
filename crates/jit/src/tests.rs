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
    let reference = Value::Reference(phera_value::Shared::new(RefCell::new(Value::Int(1))));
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

/// Each round has a call after the loop's head. A slice that cannot pay for
/// another one ends at the head and not at the call.
#[test]
fn slices_end_between_two_rounds() {
    let code: Code = vec![
        I::BinaryInt {
            op: Op::Add,
            dst: Reg(1),
            lhs: Reg(1),
            rhs: 1,
        },
        I::CallDirect {
            function: FunctionId(0),
            args: Reg(1),
            count: 1,
            dst: Reg(2),
            result: CallResult::Used,
            by_copy: true,
        },
        I::AssignOp {
            op: Op::Add,
            local: Reg(0),
            src: Reg(2),
        },
        I::BinaryIntBranchIf {
            op: Op::Less,
            lhs: Reg(1),
            rhs: 100,
            target: Target(0),
        },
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
    let slots = [Some(Value::Int(0)), Some(Value::Int(0)), None];
    // (budget, rounds): a round costs four units, and the next needs four
    // to get past its call.
    for (budget, rounds) in [(8, 2), (9, 2), (11, 2), (12, 3), (500, 100)] {
        let mut w = plan.layout.load(&slots, &[], &|_| None).unwrap();
        let native = native::Native::compile(&plan, &w).unwrap();
        let result = native.invoke(&mut w, budget, &[]);
        let end = match rounds {
            100 => (500 - 399) << 32 | 4,
            _ => 0,
        };
        assert_eq!(result, end, "{budget}");
        assert!(matches!(w.value(0), Some(Value::Int(sum)) if sum == rounds * (rounds + 1)));
    }
}

#[test]
fn same_code_reloads_request_inputs_and_guards_changed_types() {
    let code = vec![
        I::LoadConst {
            dst: Reg(1),
            constant: ConstId(0),
        },
        I::FetchProp {
            dst: Reg(2),
            object: Reg(3),
            path: PathId(0),
            mode: FetchMode::Read,
            is_this: true,
        },
        I::Binary {
            op: Op::Add,
            dst: Reg(0),
            lhs: Reg(1),
            rhs: Reg(2),
        },
        I::Jump { target: Target(0) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    let load = |constant, property: i64| {
        plan.layout
            .load(&[None, None, None], &[constant], &|_| {
                Some(Value::Int(property))
            })
            .unwrap()
    };
    let mut first = load(Value::Int(100), 42);
    let native = native::Native::compile(&plan, &first).unwrap();
    native.invoke(&mut first, 1, &[]);
    assert!(matches!(first.value(0), Some(Value::Int(142))));
    let mut second = load(Value::Int(5), 7);
    native.invoke(&mut second, 1, &[]);
    assert!(matches!(second.value(0), Some(Value::Int(12))));
    let mut third = load(Value::Float(5.5), 12);
    assert_eq!(native.invoke(&mut third, 1, &[]), (1 << 32) | 2);
    assert!(third.value(0).is_none());
    assert!(matches!(third.value(1),Some(Value::Double(v)) if v.get()==5.5));
}

#[test]
fn short_loop_exit_commits_and_can_go_in_again() {
    let count = I::IncLocalJump {
        local: Reg(0),
        delta: 1,
        target: Target(1),
    };
    let counters = vec![I::Nop, count, I::ReturnNull].into();
    assert!(!Plan::new(&counters, 1).unwrap().worth_compiling(false));
    let comparison = vec![
        I::Nop,
        I::IncDecLocal {
            local: Reg(0),
            dst: Reg(1),
            mode: phera_bytecode::IncDec::PostIncrement,
        },
        I::BinaryIntBranchIf {
            op: Op::Less,
            lhs: Reg(0),
            rhs: 100,
            target: Target(1),
        },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&comparison, 1).unwrap();
    assert!(!plan.worth_compiling(false));
    assert!(plan.worth_compiling(true));

    let code = vec![
        I::Nop,
        I::BinaryInt {
            op: Op::Add,
            dst: Reg(0),
            lhs: Reg(0),
            rhs: 1,
        },
        I::BinaryIntBranchIf {
            op: Op::Less,
            lhs: Reg(0),
            rhs: 3,
            target: Target(1),
        },
        I::ReturnNull,
    ]
    .into();
    let mut cache = Cache::for_worker().unwrap();
    let mut run = |slots: &[Option<Value>]| {
        cache.run(
            Dispatch::default(),
            Request {
                loops: None,
                function: None,
                snapshot: None,
                code: &code,
                ip: 1,
                slots,
                constants: &[],
                budget: 128,
                name: "short",
                resolve: &|_| None,
            },
            |_, _, _| None,
            |_| None,
            |_| None,
        )
    };
    let mut slots = [Some(Value::Int(0))];
    assert!(run(&slots).is_none());
    let exit = run(&slots).unwrap();
    assert_eq!((exit.ip, exit.work), (3, 2));
    exit.commit(|r, v| slots[r] = v);
    assert!(matches!(slots[0], Some(Value::Int(3))));
    slots[0] = Some(Value::Int(-500));
    let retry = run(&slots).unwrap();
    assert_eq!((retry.ip, retry.work), (1, 128));
    assert!(run(&slots).is_some());
}

fn method_call() -> I {
    I::CallMethod {
        site: MethodSiteId(0),
        dst: Reg(2),
        result: CallResult::Used,
    }
}

#[test]
fn disabled_worker_does_not_schedule_native_entries() {
    // Isolate the environment from parallel tests and initialize the TLS
    // switch exactly as the CLI does.
    if std::env::var_os("PHERA_JIT").as_deref() != Some("0".as_ref()) {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::disabled_worker_does_not_schedule_native_entries",
            ])
            .env("PHERA_JIT", "0")
            .status()
            .unwrap();
        assert!(result.success());
        return;
    }
    let f = Function {
        instructions: vec![
            I::BinaryInt {
                op: Op::Add,
                lhs: Reg(0),
                rhs: 1,
                dst: Reg(0),
            },
            I::BinaryIntBranchIf {
                op: Op::Less,
                lhs: Reg(0),
                rhs: 100,
                target: Target(0),
            },
            I::Return { src: Reg(0) },
        ]
        .into(),
        ..Function::default()
    };
    assert!(runtime_candidate(&f));
    assert!(!native_enabled());
    assert!(!entry_candidate(&f));
}

#[test]
fn entry_scan_takes_only_loops_that_stay_in_the_region() {
    let candidate = |ops: Vec<I>| {
        runtime_candidate(&Function {
            instructions: ops.into(),
            ..Function::default()
        })
    };
    let again = |target| I::BinaryBranchIf {
        op: Op::Less,
        lhs: Reg(0),
        rhs: Reg(1),
        target: Target(target),
    };
    let binary = |op| I::Binary {
        op,
        lhs: Reg(0),
        rhs: Reg(1),
        dst: Reg(0),
    };
    let ret = I::Return { src: Reg(0) };
    let add = binary(Op::Add);
    assert!(candidate(vec![add, again(0), ret]));
    assert!(!candidate(vec![binary(Op::Concat), again(0), ret]));
    // Forward jumps and straight code cannot earn back the way in and out.
    assert!(!candidate(vec![again(2), add, ret]));
    assert!(!candidate(vec![add, add, add, add, ret]));
    let default = I::ReceiveDefault {
        param: Reg(0),
        passed: Target(2),
    };
    let init = I::LoadNull { dst: Reg(0) };
    assert!(!candidate(vec![default, init, add, ret]));
    assert!(candidate(vec![default, init, add, again(2), ret]));
    let alloc = I::New {
        class: phera_bytecode::SymbolId(0),
    };
    let call = I::Call {
        dst: Reg(1),
        result: CallResult::Used,
    };
    let store = I::AssignProp {
        object: Reg(0),
        src: Reg(0),
        path: PathId(0),
        is_this: true,
    };
    // The region ends at the call or the write, before the jump back.
    for body in [vec![alloc, call], vec![store], vec![add, store]] {
        for end in [vec![ret], vec![again(0), ret]] {
            assert!(!candidate([body.clone(), end].concat()));
        }
    }
    assert!(!runtime_candidate(&Function {
        name: "Foo::__construct".into(),
        instructions: vec![add, again(0), I::ReturnNull].into(),
        ..Function::default()
    }));
}

#[test]
fn loops_and_stable_property_offsets() {
    let code: Code = vec![
        I::FetchProp {
            dst: Reg(0),
            object: Reg(1),
            path: PathId(0),
            mode: FetchMode::Read,
            is_this: true,
        },
        I::BinaryIntBranchIf {
            op: Op::Less,
            lhs: Reg(0),
            rhs: 0,
            target: Target(0),
        },
        I::Return { src: Reg(0) },
        I::ReturnNull,
    ]
    .into();
    assert!(runtime_candidate(&Function {
        instructions: code.clone(),
        ..Function::default()
    }));
    let mut cache = Cache::for_worker().unwrap();
    let mut read = |slot, n| {
        cache.run(
            Dispatch::default(),
            Request {
                loops: None,
                function: None,
                snapshot: None,
                code: &code,
                ip: 0,
                slots: &[None],
                constants: &[],
                budget: 128,
                name: "read",
                resolve: &|_| None,
            },
            |_, _, expected| {
                if expected.is_some_and(|s| slot != s) {
                    return None;
                }
                Some((slot, Value::Int(n)))
            },
            |_| None,
            |_| None,
        )
    };
    for _ in 0..15 {
        assert!(read(1, 1).is_none());
    }
    let first = read(1, 2).unwrap();
    assert_eq!((first.ip, first.work), (2, 0));
    assert!(matches!(first.window.value(0), Some(Value::Int(2))));
    assert!(read(2, 3).is_none());
    assert!(matches!(
        read(1, 4).unwrap().window.value(0),
        Some(Value::Int(4))
    ));
}

#[test]
fn method_loop_rechecks_receiver_shape_and_exits_before_call() {
    let code = vec![
        I::BinaryInt {
            op: Op::Add,
            lhs: Reg(3),
            dst: Reg(3),
            rhs: 1,
        },
        method_call(),
        I::LoadNull { dst: Reg(3) },
        I::Jump { target: Target(0) },
        I::ReturnNull,
    ]
    .into();
    let method = Method {
        receiver: Some(Reg(0)),
        after: 3,
        kind: MethodKind::Arithmetic {
            arg: Reg(1),
            op: Op::Add,
            rhs: 2,
        },
    };
    let plan = Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(method)).unwrap();
    let load = |n, shape: Option<Method>| {
        plan.layout.load_with(
            &[None, Some(Value::Int(n)), None, Some(Value::Int(0))],
            &[],
            |_, _| None,
            &|_| Some((shape?, None)),
        )
    };
    let mut w = load(5, Some(method)).unwrap();
    let native = native::Native::compile(&plan, &w).unwrap();
    assert_eq!(native.invoke(&mut w, 6, &[]), 0);
    assert!(matches!(w.value(2), Some(Value::Int(7))));
    assert!(matches!(w.value(3), Some(Value::Int(3))));
    // A changed target or a missing frame budget must decline the body.
    assert!(load(5, None).is_none());
    assert!(
        load(
            5,
            Some(Method {
                kind: MethodKind::Getter,
                ..method
            })
        )
        .is_none()
    );
    for (n, budget) in [(i64::MAX, 9), (1, 1)] {
        let mut w = load(n, Some(method)).unwrap();
        assert_eq!(native.invoke(&mut w, budget, &[]), budget << 32 | 1);
        assert!(matches!(w.value(3), Some(Value::Int(1))));
        assert!(w.value(2).is_none());
    }
}

#[test]
fn getter_refreshes_scalar_input_and_forbids_slow_path_edges() {
    let mut code: Code = vec![
        I::Nop,
        method_call(),
        I::Nop,
        I::Return { src: Reg(2) },
        I::ReturnNull,
    ]
    .into();
    let method = Method {
        receiver: Some(Reg(0)),
        after: 3,
        kind: MethodKind::Getter,
    };
    let plan = Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(method)).unwrap();
    let load = |v: Option<i64>| {
        plan.layout
            .load_with(&[None, None, None], &[], |_, _| None, &|_| {
                Some((method, v.map(Value::Int)))
            })
    };
    let mut first = load(Some(7)).unwrap();
    let native = native::Native::compile(&plan, &first).unwrap();
    assert_eq!(native.invoke(&mut first, 4, &[]), 3 << 32 | 3);
    assert!(matches!(first.value(2), Some(Value::Int(7))));
    let mut second = load(Some(11)).unwrap();
    native.invoke(&mut second, 4, &[]);
    assert!(matches!(second.value(2), Some(Value::Int(11))));
    assert!(load(None).is_none());
    code[0] = I::Jump { target: Target(2) };
    assert!(Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(method)).is_err());
    code[0] = I::LoadNull { dst: Reg(0) };
    assert!(Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(method)).is_err());
}

#[test]
fn guarded_method_uses_only_the_live_operation_and_its_overflow() {
    let code = vec![method_call(), I::Nop, I::Return { src: Reg(2) }].into();
    let shape = Method {
        receiver: Some(Reg(0)),
        after: 2,
        kind: MethodKind::GuardedArithmetic { arg: Reg(1) },
    };
    let plan = Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(shape)).unwrap();
    let load = |n, op, rhs| {
        plan.layout.load_with(
            &[None, Some(Value::Int(n)), None],
            &[],
            |_, _| None,
            &|_| {
                Some((
                    Method {
                        kind: MethodKind::Arithmetic {
                            arg: Reg(1),
                            op,
                            rhs,
                        },
                        ..shape
                    },
                    None,
                ))
            },
        )
    };
    let native = native::Native::compile(&plan, &load(0, Op::Add, 0).unwrap()).unwrap();
    for (n, op, rhs, expected) in [
        (i64::MAX - 2, Op::Add, 2, i64::MAX),
        (0, Op::Subtract, i32::MIN, 1 << 31),
        (7, Op::Multiply, -2, -14),
        (i64::MAX, Op::Multiply, 1, i64::MAX),
    ] {
        let mut w = load(n, op, rhs).unwrap();
        assert_eq!(native.invoke(&mut w, 3, &[]), 2 << 32 | 2);
        assert!(matches!(w.value(2),Some(Value::Int(x)) if x == expected));
    }
    let mut w = load(i64::MAX, Op::Add, 1).unwrap();
    assert_eq!(native.invoke(&mut w, 3, &[]), 3 << 32);
    assert!(w.value(2).is_none());
    assert!(load(1, Op::Divide, 2).is_none());
}

#[test]
fn counted_getter_owner_transfers_once_and_drops_on_decline() {
    let code = vec![method_call(), I::Nop, I::Return { src: Reg(2) }].into();
    let method = Method {
        receiver: Some(Reg(0)),
        after: 2,
        kind: MethodKind::Getter,
    };
    let plan = Plan::inspect(&code, 0, Some(&|_| None), &|_| Some(method)).unwrap();
    let value = Value::Array(PhpArray::from_values([Value::Int(17)], 1).into());
    let Value::Array(owner) = &value else {
        unreachable!()
    };
    let load = |dst| {
        plan.layout
            .load_with(&[None, None, dst], &[], |_, _| None, &|_| {
                Some((method, duplicate_for_return(&value)))
            })
    };
    assert!(load(duplicate_for_return(&value)).is_none());
    assert_eq!(Shared::strong_count(owner), 1);
    let mut window = load(None).unwrap();
    assert_eq!(Shared::strong_count(owner), 2);
    let native = native::Native::compile(&plan, &window).unwrap();
    assert_eq!(native.invoke(&mut window, 1, &[]), 1 << 32);
    drop(window);
    assert_eq!(Shared::strong_count(owner), 1);
    let mut window = load(None).unwrap();
    assert_eq!(native.invoke(&mut window, 3, &[]), 2 << 32 | 2);
    let mut result = None;
    Exit {
        left: None,
        lookup: None,
        counter: None,
        append: None,
        effect: false,
        cursor: None,
        trace: false,
        ip: 2,
        work: 1,
        writes: plan.layout.writes,
        window,
    }
    .commit(|dst, v| {
        assert_eq!(dst, 2);
        result = v;
    });
    assert!(matches!(result, Some(Value::Array(_))));
    assert_eq!(Shared::strong_count(owner), 2);
    drop(result);
    assert_eq!(Shared::strong_count(owner), 1);
    let reference = Value::Reference(Shared::new(RefCell::new(Value::Int(7))));
    assert!(duplicate_for_return(&reference).is_none());
}

#[test]
fn forward_edges_return_to_the_correct_vm_arm() {
    let code = vec![
        I::ReceiveDefault {
            param: Reg(1),
            passed: Target(2),
        },
        I::LoadInt {
            dst: Reg(1),
            value: 8,
        },
        I::JumpIfNotNull {
            value: Reg(0),
            target: Target(4),
            quiet: false,
        },
        I::Return { src: Reg(1) },
        I::Return { src: Reg(0) },
    ];
    let mut args = [Some(Value::Null), None];
    assert_eq!(execute(code.clone(), &mut args, &[], 8), (3, 0));
    assert!(matches!(args[1], Some(Value::Int(8))));
    let mut args = [Some(Value::Int(1)), Some(Value::Null)];
    assert_eq!(execute(code, &mut args, &[], 8), (4, 0));
    assert!(matches!(args[1], Some(Value::Null)));
}

#[test]
fn unsupported_constructor_preserves_the_branch_before_it() {
    for count in [1, 5] {
        let mut code = vec![
            I::JumpIfNot {
                condition: Reg(0),
                target: Target(3 + count),
            },
            I::New {
                class: phera_bytecode::SymbolId(0),
            },
        ];
        code.extend((0..count).map(|_| I::SendTake {
            src: Reg(1),
            of_call: false,
        }));
        code.push(I::Call {
            dst: Reg(2),
            result: CallResult::Used,
        });
        code.push(I::ReturnNull);
        for taken in [false, true] {
            let mut args = [Some(Value::Bool(taken)), Some(Value::Int(7)), None];
            let ip = if taken { 1 } else { code.len() - 1 };
            assert_eq!(execute(code.clone(), &mut args, &[], 8), (ip, 0));
            assert!(matches!(args[1], Some(Value::Int(7))));
        }
    }
}

#[test]
fn folded_arguments_survive_late_overflow_and_budget_misses() {
    let code = vec![
        I::CallDirect {
            function: FunctionId(1),
            args: Reg(0),
            count: 4,
            by_copy: true,
            dst: Reg(4),
            result: CallResult::Used,
        },
        I::Return { src: Reg(4) },
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    let args = [
        Some(Value::Int(9)),
        Some(Value::Int(5)),
        Some(Value::Int(3)),
        Some(Value::Int(2)),
        None,
    ];
    let load = |slots: &[Option<Value>]| {
        plan.layout
            .load(slots, &[], &|_| Some(Value::Int(1 | (2 << 4))))
            .unwrap()
    };
    let mut window = load(&args);
    let native = native::Native::compile(&plan, &window).unwrap();
    assert_eq!(native.invoke(&mut window, 1, &args), 1 << 32);
    assert!(window.value(4).is_none());
    assert_eq!(native.invoke(&mut window, 2, &args), 1 << 32 | 1);
    assert!(matches!(window.value(4), Some(Value::Int(14))));
    let mut large = args;
    large[3] = Some(Value::Int(i64::MAX));
    let mut window = load(&large);
    assert_eq!(native.invoke(&mut window, 2, &large), 2 << 32);
    assert!(window.value(4).is_none());
}

#[test]
fn snapshot_consumes_only_completed_rounds_and_counts_backedges() {
    let code: Code = vec![
        I::IterStart {
            iter: phera_bytecode::IterId(0),
            src: Reg(3),
            end: Target(0),
        },
        I::IterNextKeyed {
            iter: phera_bytecode::IterId(0),
            key: Reg(1),
            value: Reg(2),
            end: Target(4),
        },
        I::AssignOp {
            op: Op::Add,
            local: Reg(0),
            src: Reg(2),
        },
        I::Jump { target: Target(1) },
        I::Return { src: Reg(0) },
    ]
    .into();
    assert!(runtime_candidate(&Function {
        instructions: code.clone(),
        ..Function::default()
    }));
    let mut slow = code.to_vec();
    slow[2] = method_call();
    assert!(!runtime_candidate(&Function {
        instructions: slow.into(),
        ..Function::default()
    }));
    let plan = Plan::new(&code, 1).unwrap();
    let slots = [Some(Value::Int(0)), None, None];
    let mut w = plan.layout.load(&slots, &[], &|_| None).unwrap();
    let native = native::Native::compile(&plan, &w).unwrap();
    let array = PhpArray::from_values([Value::Int(2), Value::Int(7), Value::from("3")], 3);
    let mut cache = Cache::for_worker().unwrap();
    let mut probe = |array: &PhpArray| {
        cache.run(
            Dispatch::default(),
            Request {
                loops: None,
                function: None,
                snapshot: Some(Snapshot {
                    array,
                    next: 0,
                    tier_two: false,
                }),
                code: &code,
                ip: 1,
                slots: &slots,
                constants: &[],
                budget: 128,
                name: "snapshot",
                resolve: &|_| None,
            },
            |_, _, _| None,
            |_| None,
            |_| None,
        )
    };
    assert!(probe(&array).is_none());
    assert_eq!(probe(&array).unwrap().work, 2);
    let run = |w: &mut Window, next, budget| {
        plan.layout
            .invoke(
                w,
                Some(Snapshot {
                    array: &array,
                    tier_two: false,
                    next,
                }),
                budget,
                |w, n| native.invoke(w, n, &slots),
            )
            .unwrap()
    };
    assert_eq!(run(&mut w, 0, 2), (1, Some(2)));
    assert!(matches!(w.value(0), Some(Value::Int(9))));
    // The string must be committed as the third value before the VM
    // retries addition with PHP's numeric-string conversion.
    assert_eq!(run(&mut w, 2, 8), ((8 << 32) | 2, Some(3)));
    assert!(matches!(w.value(1), Some(Value::Int(2))));
    assert_eq!(run(&mut w, 3, 8), ((8 << 32) | 4, Some(usize::MAX)));
    let mut out = [None, None, None];
    Exit {
        left: None,
        lookup: None,
        counter: None,
        append: None,
        cursor: Some(usize::MAX),
        effect: false,
        trace: false,
        ip: 3,
        work: 0,
        writes: plan.layout.writes,
        window: w,
    }
    .commit(|r, v| out[r] = v);
    assert_eq!(
        out[2].as_ref().unwrap().as_str_bytes(),
        Some(b"3".as_slice())
    );
}

#[test]
fn tier_two_keeps_long_walks_with_a_short_body() {
    let iter = phera_bytecode::IterId(0);
    let end = Target(0);
    let (value, key) = (Reg(1), Reg(2));
    let plain = I::IterNext { iter, value, end };
    let keyed = I::IterNextKeyed {
        iter,
        key,
        value,
        end,
    };
    let walks = |next, length: usize, elements: usize, tier_two| {
        let mut code = vec![next];
        code.extend(vec![I::Nop; length]);
        code.push(I::Jump { target: Target(0) });
        let array = PhpArray::from_values((0..elements).map(|_| Value::Int(1)), elements);
        tier_two_walks(&Request {
            loops: None,
            function: None,
            snapshot: Some(Snapshot {
                array: &array,
                next: 0,
                tier_two,
            }),
            code: &code.into(),
            ip: 0,
            slots: &[],
            constants: &[],
            budget: 128,
            name: "walk",
            resolve: &|_| None,
        })
    };
    assert!(walks(plain, 1, 64, true) && !walks(plain, 1, 63, true));
    assert!(walks(plain, 3, 256, true) && !walks(plain, 3, 255, true));
    assert!(!walks(plain, 4, 256, true) && walks(keyed, 4, 256, true));
    assert!(walks(keyed, 5, 256, true) && !walks(keyed, 6, 256, true));
    assert!(!walks(plain, 1, 256, false));
}

#[test]
fn builtin_tags_distinguish_objects_from_arrays_and_scalars() {
    use phera_bytecode::TypeMask;
    for (value, mask) in [
        (Value::Null, TypeMask::NULL),
        (Value::Bool(false), TypeMask::BOOL),
        (Value::Int(12), TypeMask::INT),
        (Value::Float(f64::NAN), TypeMask::FLOAT),
        (Value::from("0"), TypeMask::STRING),
        (
            Value::Array(PhpArray::from_values([], 0).into()),
            TypeMask::ARRAY,
        ),
    ] {
        let ops = vec![
            I::BuiltinUnary {
                op: BuiltinUnary::TypeCheck(mask),
                src: Reg(0),
                dst: Reg(1),
            },
            I::BuiltinUnary {
                op: BuiltinUnary::TypeCheck(TypeMask::OBJECT),
                src: Reg(0),
                dst: Reg(2),
            },
            I::ReturnNull,
        ];
        let mut slots = [Some(value), None, None];
        assert_eq!(execute(ops.clone(), &mut slots, &[], 3), (2, 0));
        assert_eq!(slots[1], Some(Value::Bool(true)));
        assert_eq!(slots[2], Some(Value::Bool(false)));
        assert_eq!(execute(ops, &mut [None, None, None], &[], 3), (0, 0));
    }
}

#[test]
fn counted_length_and_truth_survive_nonzero_owner_index() {
    let code: Code = vec![
        I::LoadConst {
            constant: ConstId(0),
            dst: Reg(0),
        },
        I::LoadConst {
            constant: ConstId(1),
            dst: Reg(1),
        },
        I::BuiltinUnary {
            op: BuiltinUnary::Strlen,
            src: Reg(1),
            dst: Reg(2),
        },
        I::JumpIfNot {
            condition: Reg(1),
            target: Target(5),
        },
        I::ReturnNull,
        I::Return { src: Reg(1) },
    ]
    .into();
    let p = Plan::new(&code, 0).unwrap();
    let slots = [None, None, None];
    let mut w = p
        .layout
        .load(&slots, &[Value::from("abc"), Value::from("0")], &|_| None)
        .unwrap();
    let native = native::Native::compile(&p, &w).unwrap();
    assert_eq!(native.invoke(&mut w, 2, &slots), (2 << 32) | 5);
    assert!(matches!(w.value(2), Some(Value::Int(1))));
    let mut out = [None, None, None];
    Exit {
        left: None,
        lookup: None,
        counter: None,
        append: None,
        cursor: None,
        effect: false,
        trace: false,
        ip: 5,
        work: 0,
        writes: p.layout.writes,
        window: w,
    }
    .commit(|i, v| out[i] = v);
    assert_eq!(
        out[0].as_ref().unwrap().as_str_bytes(),
        Some(b"abc".as_slice())
    );
    assert_eq!(
        out[1].as_ref().unwrap().as_str_bytes(),
        Some(b"0".as_slice())
    );
}

fn static_init() -> I {
    I::InitStaticCall {
        class: phera_bytecode::SymbolId(0),
        method: phera_bytecode::SymbolId(1),
        binding: phera_bytecode::ClassBinding::Forward,
    }
}

#[test]
fn guarded_method_loop_rebinds_operations_and_leaves_the_call_intact_on_failure() {
    // Two live targets may share a compiled loop. No receiver or operation
    // from a previous invocation can authorize the next one.
    let code = vec![
        I::Nop,
        static_init(),
        I::SendLocal { local: Reg(0) },
        I::Call {
            dst: Reg(0),
            result: CallResult::Used,
        },
        static_init(),
        I::SendLocal { local: Reg(0) },
        I::Call {
            dst: Reg(0),
            result: CallResult::Used,
        },
        I::Jump { target: Target(1) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&code, 1).unwrap();
    assert!(plan.needs_method_leaf());
    assert_eq!(plan.layout.effect, None);
    let load = |x, op, n| {
        plan.layout
            .load_with(
                &[Some(Value::Int(x))],
                &[],
                |i, _| {
                    Some(Value::Int(if i == 0 {
                        method_operand(op, n)?
                    } else {
                        method_operand(Op::Multiply, 2)?
                    }))
                },
                &|_| None,
            )
            .unwrap()
    };
    let mut w = load(5, Op::Subtract, 1);
    let native = native::Native::compile(&plan, &w).unwrap();
    assert_eq!(native.invoke(&mut w, 3, &[]), 1);
    assert!(matches!(w.value(0), Some(Value::Int(8))));
    let mut w = load(3, Op::Multiply, 4);
    assert_eq!(native.invoke(&mut w, 3, &[]), 1);
    assert!(matches!(w.value(0), Some(Value::Int(24))));
    let mut w = load(i64::MAX - 1, Op::Add, 1);
    assert_eq!(native.invoke(&mut w, 3, &[]), (2 << 32) | 4);
    assert!(matches!(w.value(0), Some(Value::Int(i64::MAX))));
    let mut w = load(7, Op::Add, 1);
    assert_eq!(native.invoke(&mut w, 1, &[]), (1 << 32) | 1);
    assert!(matches!(w.value(0), Some(Value::Int(7))));
    assert!(
        plan.layout
            .load(&[Some(Value::Int(1))], &[], &|_| None)
            .is_none()
    );
    let mut invalid = code.to_vec();
    invalid[7] = I::Jump { target: Target(2) };
    assert!(Plan::new(&invalid.into(), 1).is_none());
}

#[test]
fn method_handoff_guards_arguments_and_preserves_cold_entry_schedule() {
    for init in [
        static_init(),
        I::InitMethodCall {
            receiver: Reg(1),
            method: phera_bytecode::NameId(0),
        },
    ] {
        let code = vec![
            init,
            I::SendLocal { local: Reg(0) },
            I::SendLocal { local: Reg(0) },
            I::Call {
                dst: Reg(2),
                result: CallResult::Used,
            },
            I::Return { src: Reg(2) },
        ]
        .into();
        let plan = Plan::new(&code, 0).unwrap();
        assert_eq!(plan.layout.effect, Some(0));
        assert!(plan.worth_compiling(true));
        assert!(!plan.worth_compiling(false));
        let mut w = plan
            .layout
            .load(&[None, None, None], &[], &|_| None)
            .unwrap();
        let native = native::Native::compile(&plan, &w).unwrap();
        assert_eq!(native.invoke(&mut w, 5, &[]), 5 << 32);
        w.set(0, Some(&Value::Int(2)));
        if matches!(init, I::InitMethodCall { .. }) {
            assert_eq!(native.invoke(&mut w, 5, &[]), 5 << 32);
            w.tags[1] = OBJECT;
        }
        assert_eq!(native.invoke(&mut w, 5, &[]), (5 << 32) | EFFECT as u64);
        assert_eq!(native.invoke(&mut w, 1, &[]), 1 << 32);
    }
}

#[test]
fn projected_method_rebinds_tags_ownership_and_operation() {
    let code = vec![
        static_init(),
        I::SendLocal { local: Reg(0) },
        I::Call {
            dst: Reg(1),
            result: CallResult::Used,
        },
        I::Return { src: Reg(1) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    assert!(plan.layout.projection.is_some());
    let slots = [None, None];
    assert!(plan.layout.load(&slots, &[], &|_| None).is_none());
    let load = |input: Projected| {
        let once = std::cell::Cell::new(Some(input));
        plan.layout
            .load_guarded(None, &slots, &[], |_, _| None, &|_| None, &|_| once.take())
            .unwrap()
    };
    let array = Shared::new(PhpArray::from_values([Value::Int(1)], 1));
    let mut w = load(Projected::Return(Value::Array(array.clone())));
    let native = native::Native::compile(&plan, &w).unwrap();
    assert_eq!(native.invoke(&mut w, 1, &slots), 1 << 32);
    assert_eq!(w.tags[1], UNDEF);
    assert_eq!(Shared::strong_count(&array), 2);
    drop(w);
    assert_eq!(Shared::strong_count(&array), 1);
    let mut w = load(Projected::Return(Value::Array(array.clone())));
    assert_eq!(native.invoke(&mut w, 2, &slots), (1 << 32) | 3);
    let mut out = None;
    Exit {
        left: None,
        lookup: None,
        counter: None,
        append: None,
        ip: 3,
        work: 1,
        effect: false,
        cursor: None,
        trace: false,
        writes: plan.layout.writes,
        window: w,
    }
    .commit(|i, value| {
        assert_eq!(i, 1);
        out = value;
    });
    assert_eq!(Shared::strong_count(&array), 2);
    drop(out);
    assert_eq!(Shared::strong_count(&array), 1);
    for (input, expected) in [
        (Value::Null, false),
        (Value::Bool(false), true),
        (Value::from(""), true),
    ] {
        let mut w = load(Projected::Isset(input));
        assert_eq!(native.invoke(&mut w, 2, &slots), (1 << 32) | 3);
        assert_eq!((w.tags[1], w.bits[1]), (BOOL, u64::from(expected)));
    }
    let mut overflow = load(Projected::Arithmetic {
        lhs: i64::MAX,
        encoded: method_operand(Op::Add, 1).unwrap(),
    });
    assert_eq!(native.invoke(&mut overflow, 8, &slots), 8 << 32);
    assert_eq!(overflow.tags[1], UNDEF);
}

#[test]
fn packaged_prefix_never_starts_an_unresolved_call() {
    let code = vec![
        I::LoadConst {
            dst: Reg(1),
            constant: ConstId(0),
        },
        method_call(),
        I::ReturnNull,
    ]
    .into();
    assert!(Plan::new(&code, 0).is_none());
    let plan = Plan::inspect_region(
        &code,
        0,
        Some(&|_| None),
        &|_| None,
        Some(&Function::default()),
    )
    .unwrap();
    assert_eq!(plan.ops.len(), 1);
    assert_eq!(plan.layout.effect, None);
    let mut window = plan
        .layout
        .load(&[None, None, None], &[Value::from("argument")], &|_| None)
        .unwrap();
    let native = native::Native::compile(&plan, &window).unwrap();
    assert_eq!(native.invoke(&mut window, 8, &[]), (8 << 32) | 1);
    assert_eq!(window.tags[1], STRING);
    assert_eq!(window.tags[2], UNDEF);
}

#[test]
fn instanceof_branches_recheck_the_live_answer_and_keep_the_operand_invariant() {
    let code = vec![
        I::InstanceOfBranchIf {
            src: Reg(0),
            class: phera_bytecode::SymbolId(0),
            target: Target(3),
        },
        I::LoadBool {
            dst: Reg(1),
            value: false,
        },
        I::Return { src: Reg(1) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    let load = |answer| {
        plan.layout
            .load(&[None, None], &[], &|_| Some(Value::Bool(answer)))
            .unwrap()
    };
    let mut w = load(true);
    let native = native::Native::compile(&plan, &w).unwrap();
    assert_eq!(native.invoke(&mut w, 2, &[]), (2 << 32) | 3);
    assert_eq!(w.tags[1], UNDEF);
    let mut w = load(false);
    assert_eq!(native.invoke(&mut w, 2, &[]), (2 << 32) | 2);
    assert_eq!((w.tags[1], w.bits[1]), (BOOL, 0));
    let mut invalid = code.to_vec();
    invalid[1] = I::LoadNull { dst: Reg(0) };
    assert!(Plan::new(&invalid.into(), 0).is_none());
}

#[test]
fn conditional_class_read_preserves_the_native_prefix() {
    let code = vec![
        I::JumpIfNot {
            condition: Reg(0),
            target: Target(4),
        },
        I::Move {
            dst: Reg(2),
            src: Reg(1),
        },
        I::InstanceOf {
            src: Reg(2),
            dst: Reg(3),
            class: phera_bytecode::SymbolId(0),
        },
        I::Return { src: Reg(3) },
        I::ReturnNull,
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    assert_eq!(plan.ops.len(), 2);
    assert!(plan.layout.inputs.is_empty());
    let slots = [Some(Value::Bool(false)), None, None, None];
    let mut window = plan.layout.load(&slots, &[], &|_| None).unwrap();
    let native = native::Native::compile(&plan, &window).unwrap();
    assert_eq!(native.invoke(&mut window, 8, &slots), (8 << 32) | 4);
    assert_eq!(window.tags[2], UNDEF);
}

#[test]
fn coalesce_publishes_only_the_selected_owner_and_rejects_bad_edges() {
    let dst = Reg(2);
    let mut ops = vec![
        I::Fetch {
            dst,
            path: PathId(0),
            mode: FetchMode::Quiet,
        },
        I::JumpIfNotNull {
            value: dst,
            target: Target(3),
            quiet: false,
        },
        I::Move { dst, src: Reg(1) },
        I::Return { src: dst },
    ];
    let code = Code::from(ops.clone());
    let plan = Plan::new(&code, 0).unwrap();
    let slots = [None, Some(Value::from("absent")), None];
    let load = |value: &Value| {
        plan.layout
            .load(&slots, &[], &|_| duplicate_for_return(value))
            .unwrap()
    };
    let native = native::Native::compile(&plan, &load(&Value::Null)).unwrap();
    for (value, expected) in [
        (Value::Null, "absent"),
        (Value::from("0"), "0"),
        (Value::from(""), ""),
    ] {
        let mut window = load(&value);
        assert_eq!(native.invoke(&mut window, 3, &slots), 3 << 32 | 3);
        let mut written = None;
        Exit {
            left: None,
            lookup: None,
            counter: None,
            append: None,
            effect: false,
            cursor: None,
            trace: false,
            ip: 3,
            work: 0,
            writes: plan.layout.writes,
            window,
        }
        .commit(|dst, v| {
            assert_eq!(dst, 2);
            written = v;
        });
        assert_eq!(written.unwrap().as_str_bytes(), Some(expected.as_bytes()));
    }
    ops[1] = I::JumpIfNotNull {
        value: dst,
        target: Target(2),
        quiet: false,
    };
    assert!(expression::Expression::plan(&ops, &|_| None).is_none());
}

#[test]
fn concat_rechecks_tags_before_allocating_or_writing_the_return() {
    let code = vec![
        I::Binary {
            op: Op::Concat,
            lhs: Reg(0),
            rhs: Reg(1),
            dst: Reg(2),
        },
        I::Return { src: Reg(2) },
    ]
    .into();
    let plan = Plan::new(&code, 0).unwrap();
    let load = |right| {
        plan.layout
            .load(&[Some(Value::from("a\0")), Some(right), None], &[], &|_| {
                None
            })
            .unwrap()
    };
    let mut window = load(Value::from("b"));
    let native = native::Native::compile(&plan, &window).unwrap();
    let invoke = |window: &mut Window| {
        plan.layout
            .invoke(window, None, 3, |w, b| native.invoke(w, b, &[]))
            .unwrap()
            .0
    };
    assert_eq!(invoke(&mut window), 3 << 32 | 1);
    assert_eq!(
        window.retained[0].as_ref().unwrap().as_str_bytes(),
        Some(b"a\0b".as_slice())
    );
    let mut window = load(Value::Int(9));
    assert_eq!(invoke(&mut window), 3 << 32);
    assert_eq!(window.tags[2], UNDEF);
}

#[test]
fn counter_resumes_before_overflow_and_after_completed_calls() {
    // The omitted slow path is represented by a Nop. A late overflow
    // must publish the result and work of just the preceding calls.
    let code: Code = vec![
        I::Nop,
        method_call(),
        I::Nop,
        I::AssignOpTake {
            op: Op::Add,
            local: Reg(1),
            src: Reg(2),
        },
        I::Jump { target: Target(1) },
        I::ReturnNull,
    ]
    .into();
    let method = Method {
        receiver: Some(Reg(0)),
        after: 3,
        kind: MethodKind::Counter {
            arg: None,
            delta: 1,
        },
    };
    let plan = Plan::inspect(&code, 1, Some(&|_| None), &|_| Some(method)).unwrap();
    let execute = |first: i64, sum: i64, budget: u64| {
        let slots = [None, Some(Value::Int(sum)), None];
        let mut w = plan
            .layout
            .load_with(&slots, &[], |_, _| None, &|_| {
                Some((method, Some(Value::Int(first))))
            })
            .unwrap();
        let native = native::Native::compile(&plan, &w).unwrap();
        let r = native.invoke(&mut w, budget, &slots);
        (
            r as u32,
            budget - (r >> 32),
            w.bits[REGS] as i64,
            w.bits[1] as i64,
        )
    };
    assert_eq!(execute(0, 0, 1), (1, 0, 0, 0));
    assert_eq!(execute(0, 0, 6), (1, 6, 3, 6));
    // One unit is left, which the call of a fourth round needs.
    assert_eq!(execute(0, 0, 7), (1, 7, 3, 6));
    assert_eq!(execute(i64::MAX - 1, 0, 10), (1, 2, i64::MAX, i64::MAX));
    assert_eq!(execute(0, i64::MAX, 10), (3, 1, 1, i64::MAX));
    let alias = Method {
        kind: MethodKind::Counter {
            arg: Some(Reg(1)),
            delta: 1,
        },
        ..method
    };
    assert!(Plan::inspect(&code, 1, Some(&|_| None), &|_| Some(alias)).is_err());
    let wrong = Method {
        kind: MethodKind::Counter {
            arg: None,
            delta: -1,
        },
        ..method
    };
    assert!(
        plan.layout
            .load_with(&[None, None, None], &[], |_, _| None, &|_| Some((
                wrong,
                Some(Value::Int(0))
            )))
            .is_none()
    );
}

#[test]
fn guarded_isset_loop_preserves_the_initializer_on_a_hit() {
    use phera_bytecode::{NameId, Parameter};
    let parameter = |name| Parameter {
        name: NameId(name),
        default_display: None,
        ty: None,
        by_reference: false,
        variadic: false,
        has_default: false,
        line: 1,
    };
    let empty = Value::Array(Shared::new(PhpArray::new()));
    let mut f = Function {
        parameters: vec![parameter(0), parameter(1)],
        locals: vec![NameId(0), NameId(1), NameId(2)],
        registers: 5,
        instructions: vec![
            I::LoadConst {
                dst: Reg(3),
                constant: ConstId(0),
            },
            I::Assign {
                local: Reg(2),
                src: Reg(3),
            },
            I::Jump { target: Target(4) },
            I::ReturnNull,
            I::FetchIndex {
                dst: Reg(4),
                base: Reg(0),
                index: Reg(1),
                path: PathId(0),
                mode: FetchMode::Isset,
            },
            I::JumpIfNotNull {
                value: Reg(4),
                quiet: false,
                target: Target(8),
            },
            I::Clear { reg: Reg(4) },
            I::Jump { target: Target(10) },
            I::Clear { reg: Reg(4) },
            I::Jump { target: Target(3) },
            I::Return { src: Reg(1) },
            I::ReturnNull,
        ]
        .into(),
        ..Function::default()
    };
    let plan = lookup::plan(&f.instructions).unwrap();
    let load = |key| {
        let values = Shared::new(PhpArray::from_values([Value::Null, Value::Bool(false)], 2));
        let slots = [Some(Value::Array(values)), Some(key), None, None, None];
        plan.layout.load_guarded(
            Some(&f),
            &slots,
            std::slice::from_ref(&empty),
            |_, _| None,
            &|_| None,
            &|_| None,
        )
    };
    let native = native::Native::compile(&plan, &load(Value::Int(0)).unwrap()).unwrap();
    for (key, expected) in [(0, 10), (1, 0), (2, 10)] {
        let mut window = load(Value::Int(key)).unwrap();
        assert_eq!(native.invoke(&mut window, 7, &[]), (7 << 32) | expected);
        assert_eq!(window.take(2).is_some(), expected != 0);
    }
    assert!(load(Value::Null).is_none());
    f.instructions[7] = I::Jump { target: Target(9) };
    assert!(lookup::plan(&f.instructions).is_none());
}
