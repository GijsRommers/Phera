//! Calls with argument names that compile like calls without them.

use phera_bytecode::{Constant, Instruction};
use phera_compiler::{NativeFunction, NativeFunctions, NativeParameter};

fn parameter(name: &'static str, default: Option<Constant>) -> NativeParameter {
    NativeParameter { name, default }
}

/// The instructions of `function f` in `source`, where `json_decode()` and
/// `preg_match()` are built in.
fn body(source: &str) -> Vec<Instruction> {
    let natives = NativeFunctions {
        lookup: &|name| {
            Some(match name {
                "json_decode" => NativeFunction::Direct {
                    positional: 4,
                    by_reference: 0,
                },
                "preg_match" => NativeFunction::Direct {
                    positional: 5,
                    by_reference: 1 << 2,
                },
                _ => return None,
            })
        },
        parameters: &|name| match name {
            "json_decode" => vec![
                parameter("json", None),
                parameter("associative", Some(Constant::Null)),
                parameter("depth", Some(Constant::Int(512))),
                parameter("flags", Some(Constant::Int(0))),
            ],
            "preg_match" => vec![
                parameter("pattern", None),
                parameter("subject", None),
                parameter("matches", None),
                parameter("flags", Some(Constant::Int(0))),
                parameter("offset", Some(Constant::Int(0))),
            ],
            _ => Vec::new(),
        },
        fold_string_call: &|_, _| None,
        class_constant: &|_, _| None,
    };
    let source = format!("<?php function add($a, $b, $c = 3) {{ return $a; }} {source}");
    let unit = phera_compiler::compile_bytes_with_natives(source.as_bytes(), "test.php", &natives)
        .expect("valid PHP");
    unit.functions
        .into_iter()
        .find(|function| function.name.ends_with('f'))
        .expect("function f")
        .instructions
        .to_vec()
}

fn is_direct(code: &[Instruction]) -> bool {
    let direct = code.iter().any(|instruction| {
        matches!(
            instruction,
            Instruction::CallDirect { .. } | Instruction::CallNativeDirect { .. }
        )
    });
    let general = code.iter().any(|instruction| {
        matches!(
            instruction,
            Instruction::InitCall { .. } | Instruction::NameArgument { .. }
        )
    });
    assert_ne!(direct, general, "{code:?}");
    direct
}

#[test]
fn a_name_in_its_place_changes_nothing() {
    for (named, positional) in [
        ("add(a: $x, b: $y)", "add($x, $y)"),
        ("add($x, b: $y, c: 1)", "add($x, $y, 1)"),
        ("json_decode(json: $x)", "json_decode($x)"),
        (
            "json_decode($x, associative: true)",
            "json_decode($x, true)",
        ),
    ] {
        let compiled = |call: &str| body(&format!("function f($x, $y) {{ return {call}; }}"));
        assert_eq!(compiled(named), compiled(positional), "{named}");
        assert!(is_direct(&compiled(named)), "{named}");
    }
}

#[test]
fn arguments_in_another_order_go_to_their_parameters() {
    let code = body("function f($x, $y) { return add(b: $y, a: $x); }");
    assert!(is_direct(&code));
    let first = code.iter().find_map(|instruction| match instruction {
        Instruction::CallDirect { args, count, .. } => {
            assert_eq!(*count, 2);
            Some(args.0)
        }
        _ => None,
    });
    let first = first.expect("a direct call");
    let moves: Vec<_> = code
        .iter()
        .filter_map(|instruction| match instruction {
            Instruction::Move { dst, src } => Some((dst.0, src.0)),
            _ => None,
        })
        .collect();
    // PHP evaluates them as written: `$y` first.
    assert_eq!(moves, [(first + 1, 1), (first, 0)]);
}

#[test]
fn a_built_in_function_gets_the_defaults_that_a_name_skips() {
    let code = body("function f($x) { return json_decode($x, flags: 4); }");
    assert!(is_direct(&code));
    assert!(
        code.iter()
            .any(|instruction| matches!(instruction, Instruction::LoadInt { value: 512, .. })),
        "{code:?}"
    );
    assert!(
        code.iter().any(|instruction| matches!(
            instruction,
            Instruction::CallNativeDirect { count: 4, .. }
        )),
        "{code:?}"
    );
}

#[test]
fn a_reference_goes_to_the_parameter_that_takes_one() {
    let direct =
        "function f($s) { preg_match(matches: $m, pattern: '/a/', subject: $s); return $m; }";
    let code = body(direct);
    assert!(is_direct(&code));
    assert!(
        code.iter()
            .any(|instruction| matches!(instruction, Instruction::MakeReference { .. })),
        "{code:?}"
    );
    let element = "function f($s) { preg_match('/a/', $s, matches: $s->m); return $s; }";
    assert!(!is_direct(&body(element)));
}

#[test]
fn what_php_reports_or_shows_is_left_to_the_run_time() {
    for call in [
        "add($x, a: 1)",                   // passed twice
        "add($x, b: 1, d: 2)",             // unknown
        "add(b: 1)",                       // $a is required
        "add($x, c: 1)",                   // so is $b
        "add(a: $x, c: 1)",                // func_num_args() would tell
        "add(...$x, b: 1)",                // unpacked
        "json_decode(flags: 1)",           // $json is required
        "json_decode($x, json: 1)",        // passed twice
        "json_decode($x, flag: 1)",        // unknown
        "preg_match('/a/', $x, flags: 1)", // no default for a reference
    ] {
        let code = body(&format!("function f($x) {{ return {call}; }}"));
        assert!(!is_direct(&code), "{call}: {code:?}");
    }
}
