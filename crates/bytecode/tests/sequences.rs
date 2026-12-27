#![cfg(feature = "compiled-sequences")]

use phera_bytecode::{
    BinaryOp, CallResult, Code, ConstId, Instruction as I, Reg, SymbolId, Target, sequences::Op,
};

fn chain() -> Code {
    Code::from(vec![
        I::GuardBuiltin {
            function: SymbolId(0),
            call: Target(6),
        },
        I::Move {
            dst: Reg(10),
            src: Reg(0),
        },
        I::Move {
            dst: Reg(11),
            src: Reg(1),
        },
        I::LoadInt {
            dst: Reg(12),
            value: -1,
        },
        I::CallNativeDirect {
            function: SymbolId(1),
            args: Reg(10),
            count: 3,
            dst: Reg(2),
            result: CallResult::Used,
        },
        I::Jump { target: Target(7) },
        I::Nop,
        I::AssignTake {
            local: Reg(3),
            src: Reg(2),
        },
        I::LoadConst {
            dst: Reg(4),
            constant: ConstId(0),
            once: false,
        },
        I::BinaryBranch {
            op: BinaryOp::Identical,
            lhs: Reg(3),
            rhs: Reg(4),
            target: Target(12),
        },
        I::Clear { reg: Reg(4) },
        I::Jump { target: Target(0) },
        I::Move {
            dst: Reg(10),
            src: Reg(3),
        },
        I::CallNativeDirect {
            function: SymbolId(2),
            args: Reg(10),
            count: 1,
            dst: Reg(5),
            result: CallResult::Used,
        },
        I::Jump { target: Target(0) },
    ])
}

#[test]
fn lower_both_successors_and_exit_before_each_backedge() {
    let code = chain();
    let plan = code.sequences();
    let Some(Op::Call(first)) = plan.at(0) else {
        panic!()
    };
    assert!(first.guarded);
    assert_eq!(first.integers, [1, -1]);
    assert_eq!(first.registers, 1);
    assert_eq!(first.next, 7);
    assert!(matches!(plan.at(7), Some(Op::Take { local: Reg(3), .. })));
    assert!(matches!(
        plan.at(8),
        Some(Op::LiteralBranch {
            same: false,
            target: 12,
            ..
        })
    ));
    assert!(matches!(plan.at(10), Some(Op::Clear(_))));
    assert!(plan.at(11).is_none());
    let Some(Op::Call(second)) = plan.at(12) else {
        panic!()
    };
    assert!(!second.guarded);
    assert_eq!(second.source, 3);
    assert_eq!(second.next, 14);
    assert!(plan.at(14).is_none());
    assert!(plan.at(usize::MAX).is_none());
}

#[test]
fn plans_are_shared_until_code_changes() {
    let mut code = chain();
    let original = code.clone();
    assert!(std::ptr::eq(original.sequences(), code.sequences()));
    code[2] = I::Move {
        dst: Reg(12),
        src: Reg(1),
    };
    assert!(code.sequences().at(0).is_none());
    assert!(original.sequences().at(0).is_some());
    let mut short = Code::from(original[..6].to_vec());
    assert!(short.sequences().at(0).is_none());
    short.push(I::Nop);
    assert!(short.sequences().at(0).is_some());
}

#[test]
fn reject_invalid_scratch_ranges_side_effects_and_backward_jumps() {
    for (pc, bad) in [
        (2, I::Clear { reg: Reg(1) }),
        (
            3,
            I::Move {
                dst: Reg(12),
                src: Reg(256),
            },
        ),
        (
            4,
            I::CallNativeDirect {
                function: SymbolId(1),
                args: Reg(10),
                count: 1,
                dst: Reg(2),
                result: CallResult::Used,
            },
        ),
        (5, I::Jump { target: Target(0) }),
    ] {
        let mut code = chain();
        code[pc] = bad;
        assert!(code.sequences().at(0).is_none());
    }
}

fn guarded_expression() -> Code {
    use phera_bytecode::{NameId, PathId};
    let join = I::Binary {
        op: BinaryOp::Concat,
        dst: Reg(4),
        lhs: Reg(4),
        rhs: Reg(5),
    };
    Code::from(vec![
        I::GuardBuiltin {
            function: SymbolId(0),
            call: Target(11),
        },
        I::LoadConst {
            dst: Reg(4),
            constant: ConstId(1),
            once: false,
        },
        I::FetchNamedClassConstant {
            dst: Reg(5),
            class: SymbolId(2),
            name: NameId(3),
        },
        join,
        I::LoadConst {
            dst: Reg(5),
            constant: ConstId(4),
            once: false,
        },
        join,
        I::Move {
            dst: Reg(8),
            src: Reg(4),
        },
        I::Move {
            dst: Reg(9),
            src: Reg(1),
        },
        I::MakeReference {
            dst: Reg(10),
            path: PathId(0),
        },
        I::CallNativeDirect {
            function: SymbolId(1),
            args: Reg(8),
            count: 3,
            dst: Reg(2),
            result: CallResult::Used,
        },
        I::Jump { target: Target(12) },
        I::ReturnNull,
        I::Clear { reg: Reg(2) },
    ])
}

#[test]
fn snapshot_plans_preserve_bytecode_and_do_not_leak_between_owners() {
    let source = guarded_expression();
    let mut left = source.clone();
    let mut right = source.clone();
    assert!(source.sequences().at(0).is_none());
    left.link_string_arguments(|_| None);
    assert!(std::ptr::eq(source.sequences(), left.sequences()));
    for (owner, id) in [(&mut left, 11), (&mut right, 12)] {
        owner.link_string_arguments(|arg| {
            assert_eq!(
                (arg.prefix.0, arg.class.0, arg.name.0, arg.suffix.0),
                (1, 2, 3, 4)
            );
            assert_eq!(arg.scratch, [Reg(4), Reg(5)]);
            assert_eq!(arg.call.next, 12);
            Some(ConstId(id))
        });
        assert_eq!(*owner, source);
        assert!(matches!(owner.sequences().at(12), Some(Op::Clear(Reg(2)))));
        assert!(owner.sequences().at(1).is_none());
    }
    let fork = left.clone();
    left[1] = I::Nop;
    assert!(left.sequences().at(0).is_none());
    assert!(source.sequences().at(0).is_none());
    for (owner, id) in [(fork, 11), (right, 12)] {
        let plan = owner.sequences();
        let Some(Op::Output(call)) = plan.at(0) else {
            panic!()
        };
        assert!(
            matches!(call.first, phera_bytecode::sequences::Source::Constant(ConstId(n)) if n == id)
        );
        let next = usize::from(call.next);
        assert!(next > owner.len());
        assert!(plan.at(owner.len()).is_none());
        assert!(matches!(plan.at(next), Some(Op::Clear(Reg(4)))));
        assert!(matches!(plan.at(next + 1), Some(Op::Clear(Reg(5)))));
        assert!(matches!(plan.at(next + 2), Some(Op::Jump(12))));
    }
}

#[test]
fn snapshot_arguments_require_both_joins_and_exact_data_flow() {
    for (pc, other) in [
        (
            3,
            I::Binary {
                op: BinaryOp::Add,
                dst: Reg(4),
                lhs: Reg(4),
                rhs: Reg(5),
            },
        ),
        (
            4,
            I::LoadConst {
                dst: Reg(3),
                constant: ConstId(4),
                once: false,
            },
        ),
        (
            5,
            I::Binary {
                op: BinaryOp::Concat,
                dst: Reg(4),
                lhs: Reg(5),
                rhs: Reg(4),
            },
        ),
        (
            6,
            I::Move {
                dst: Reg(8),
                src: Reg(5),
            },
        ),
        (
            7,
            I::Move {
                dst: Reg(9),
                src: Reg(8),
            },
        ),
        (10, I::Jump { target: Target(0) }),
    ] {
        let mut code = guarded_expression();
        code[pc] = other;
        code.link_string_arguments(|_| panic!("unexpected lookup at {pc}"));
        assert!(code.sequences().at(0).is_none());
    }
}
