use phera_bytecode::{Instruction as I, WordOpcode as W, *};
use phera_compiler::{compile_bytes, lower_to_word_ops, lower_word_unit};
use std::{fs, path::Path};

fn verify(f: &Function) -> WordFunction<'_> {
    let w = lower_to_word_ops(f);
    assert_eq!(
        w.expand(&[]).as_deref(),
        Some(&f.instructions[..]),
        "{}",
        f.name
    );
    assert_eq!(w.lines, f.lines);
    assert_eq!(w.handlers, f.handlers);
    for h in w.handlers {
        for pc in [Some(h.start), Some(h.end), h.catch, h.finally]
            .into_iter()
            .flatten()
        {
            assert!(w.word_pc(pc).is_some());
        }
    }
    for site in w.sites {
        assert!(w.word_pc(site.after).is_some());
    }
    for pc in 0..w.ops.len() {
        let range = w.source_range(pc);
        assert_eq!(w.lines[range.clone()], f.lines[range]);
    }
    w
}

#[test]
fn census() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks");
    let mut files = vec![
        root.join("bench-framework-patterns.php"),
        root.join("bench-calls.php"),
    ];
    let zend = std::env::var_os("PHERA_ZEND_BENCH")
        .map(Into::into)
        .unwrap_or(root.join("Zend/bench.php"));
    if zend.exists() {
        files.push(zend);
    }
    for file in files {
        let u = compile_bytes(&fs::read(&file).unwrap(), file.to_str().unwrap()).unwrap();
        let (mut before, mut after, mut aux, mut old_fast, mut new_fast) = (0, 0, 0, 0, 0);
        for f in std::iter::once(&u.main).chain(&u.functions) {
            let w = verify(f);
            before += f.instructions.len();
            after += w.ops.len();
            aux += w.aux.len();
            // Simulate one visit per site, assuming successful method entry.
            // No invented loop trip counts or branch probabilities.
            let mut pc = 0;
            while pc < f.instructions.len() {
                old_fast += 1;
                if let I::CallMethod { site, .. } = f.instructions[pc] {
                    pc = f.method_sites[site.index()].after.index();
                } else {
                    pc += 1;
                }
            }
            let mut pc = 0;
            while pc < w.ops.len() {
                new_fast += 1;
                if let I::CallMethod { site, .. } = f.instructions[w.source_range(pc).start] {
                    pc = w.word_pc(f.method_sites[site.index()].after).unwrap();
                } else {
                    pc += 1;
                }
            }
        }
        let bytes = before * size_of::<Instruction>();
        let compact = after * size_of::<WordOp>();
        println!(
            "{} static {before}->{after} ({:.2}% fewer), fast {old_fast}->{new_fast}, bytes {bytes}->{compact} ({:.2}% smaller), aux {aux}",
            file.display(),
            100. - 100. * after as f64 / before as f64,
            100. - 100. * compact as f64 / bytes as f64
        );
        assert!(compact + aux * size_of::<WordAux>() <= bytes / 2);
    }
}

#[test]
fn lines_handlers_and_wide_slots() {
    let php = r#"<?php function gen(&$a) {
      foreach ($a as &$x) { try { yield fn() => $x + fail(); }
        catch (Throwable $e) { throw $e; } finally { echo $x; } }
    }"#;
    let u = compile_bytes(php.as_bytes(), "edge.php").unwrap();
    for f in &u.functions {
        verify(f);
    }
    let f = Function {
        registers: 600,
        instructions: vec![
            I::LoadInt {
                dst: Reg(512),
                value: i32::MIN,
            },
            I::Return { src: Reg(512) },
        ]
        .into(),
        lines: vec![1, 2],
        ..Default::default()
    };
    assert_eq!(verify(&f).aux.len(), 2);
}

#[test]
fn linked_guards_and_all_direct_arities() {
    let mut u = CompiledUnit::default();
    u.symbols.push(Symbol {
        name: "strlen".into(),
        written: "strlen".into(),
        fallback: None,
    });
    let function = SymbolId(0);
    let mut code = vec![I::GuardBuiltin {
        function,
        call: Target(5),
    }];
    for count in 0..4 {
        code.push(I::CallNativeDirect {
            function,
            args: Reg(1),
            count,
            dst: Reg(0),
            result: CallResult::Used,
        });
    }
    code.push(I::ReturnNull);
    u.main.instructions = code.into();
    u.main.lines = vec![1; 6];
    u.main.registers = 4;
    assert_eq!(verify(&u.main).ops.len(), 6);
    let linked = lower_word_unit(&u, 12, &[function], &[function]);
    assert!(linked.functions_at(13).is_none());
    let w = &linked.functions_at(12).unwrap()[0];
    assert_eq!(w.ops.len(), 5);
    assert_eq!(w.outgoing_arg_slots, 3);
    assert_eq!(w.expand(&linked.natives).unwrap(), &u.main.instructions[..]);
    for i in 0..4 {
        assert_eq!(w.ops[i].op, W::CallFramelessNative0 as u8 + i as u8);
    }
}

#[test]
#[ignore = "full upstream PHPT corpus"]
fn upstream() {
    fn visit(dir: &Path, count: &mut usize) {
        for entry in fs::read_dir(dir).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                visit(&p, count);
                continue;
            }
            if p.extension().is_none_or(|x| x != "phpt") {
                continue;
            }
            let bytes = fs::read(&p).unwrap();
            let Some(start) = bytes.windows(8).position(|s| s == b"--FILE--") else {
                continue;
            };
            let body = &bytes[start + 8..];
            let end = body
                .windows(3)
                .position(|s| s == b"\n--")
                .unwrap_or(body.len());
            if let Ok(u) = compile_bytes(&body[..end], p.to_str().unwrap()) {
                for f in std::iter::once(&u.main).chain(&u.functions) {
                    verify(f);
                }
                *count += 1;
            }
        }
    }
    let mut count = 0;
    visit(Path::new("../../tests/upstream"), &mut count);
    visit(Path::new("../../tests/fixtures"), &mut count);
    println!("round-tripped {count} compiled fixtures");
    assert!(count > 4000);
}

#[test]
fn branches_require_dead_results_and_single_entry() {
    let branch = |target, read| {
        let f = Function {
            registers: 4,
            lines: vec![10, 11, 12, 13, 14],
            instructions: vec![
                I::LoadConst {
                    dst: Reg(1),
                    constant: ConstId(1),
                    once: true,
                },
                I::Binary {
                    dst: Reg(2),
                    lhs: Reg(0),
                    rhs: Reg(1),
                    op: BinaryOp::Identical,
                },
                I::JumpIfNot {
                    condition: Reg(2),
                    target: Target(target),
                },
                I::ReturnNull,
                I::Return { src: Reg(read) },
            ]
            .into(),
            ..Default::default()
        };
        verify(&f).ops[0].op
    };
    assert_eq!(branch(4, 0), W::IdentConstBranch as u8);
    assert_eq!(branch(4, 2), W::LoadConst as u8);
    assert_eq!(branch(1, 0), W::LoadConst as u8);
}

#[test]
fn releases_stay_after_a_throwing_operation() {
    let mut registers = RegisterSet::new(Reg(1));
    assert!(registers.push(Reg(3)));
    let mut f = Function {
        registers: 4,
        lines: vec![3, 4, 5],
        instructions: vec![
            I::Binary {
                op: BinaryOp::Divide,
                dst: Reg(0),
                lhs: Reg(3),
                rhs: Reg(1),
            },
            I::ClearSet { registers },
            I::ReturnNull,
        ]
        .into(),
        ..Default::default()
    };
    assert_eq!(verify(&f).ops[0].op, W::BinaryTake as u8);
    f.handlers.push(Handler {
        start: Target(0),
        end: Target(1),
        catch: Some(Target(2)),
        finally: None,
        exception: Reg(2),
        cleanup: vec![Reg(3), Reg(1)],
    });
    assert_eq!(verify(&f).ops.len(), 3);
}

#[test]
fn actual_namespaced_fallback_needs_a_pinned_binding() {
    use phera_compiler::{NativeFunction, NativeFunctions, compile_bytes_with_natives};
    let unit = compile_bytes_with_natives(
        b"<?php namespace App; function f($x){ return is_null($x); }",
        "guard.php",
        &NativeFunctions {
            lookup: &|name| (name == "is_null").then_some(NativeFunction::General),
            parameters: &|_| Vec::new(),
            fold_string_call: &|_, _| None,
            class_constant: &|_, _| None,
        },
    )
    .unwrap();
    let f = &unit.functions[0];
    let I::GuardBuiltin { function, .. } = f.instructions[0] else {
        panic!("missing namespace guard")
    };
    let ordinary = verify(f);
    let linked = lower_word_unit(&unit, 7, &[], &[function]);
    let body = &linked.functions_at(7).unwrap()[1];
    assert_eq!(ordinary.ops.len(), body.ops.len() + 1);
    assert_eq!(body.expand(&[]).unwrap(), &f.instructions[..]);
    assert!(body.ops.iter().any(|op| op.op == W::InitCall as u8));
}

#[test]
fn literal_returns_and_wide_immediates_are_lossless() {
    for (load, expected) in [
        (I::LoadNull { dst: Reg(1) }, W::ReturnNull),
        (
            I::LoadBool {
                dst: Reg(1),
                value: true,
            },
            W::ReturnBool,
        ),
        (
            I::LoadInt {
                dst: Reg(1),
                value: i32::MIN,
            },
            W::ReturnInt,
        ),
        (
            I::LoadConst {
                dst: Reg(1),
                constant: ConstId(u32::MAX),
                once: true,
            },
            W::ReturnConst,
        ),
        (
            I::Move {
                dst: Reg(1),
                src: Reg(0),
            },
            W::ReturnLocal,
        ),
    ] {
        let f = Function {
            locals: vec![NameId(0)],
            registers: 2,
            lines: vec![1, 2],
            instructions: vec![load, I::Return { src: Reg(1) }].into(),
            ..Default::default()
        };
        let w = verify(&f);
        assert_eq!(w.ops.len(), 1);
        assert_eq!(w.ops[0].op, expected as u8);
    }
}
