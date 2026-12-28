//! Register code for conditional reads and calls with literal arguments.
use phera_bytecode::{FetchMode, Function, Instruction as I};
use phera_compiler::{NativeFunction, NativeFunctions};

fn method(source: &str) -> Function {
    let unit = phera_compiler::compile(source, "lookup.php").unwrap();
    unit.functions
        .into_iter()
        .find(|f| f.name == "Map::find")
        .unwrap()
}

#[test]
fn successful_lookup_returns_the_quiet_read_and_the_miss_still_clears_it() {
    let f = method(
        r#"<?php
        final class Map {
            private array $items = [];
            function find(int|string $key) {
                if (isset($this->items[$key])) { return $this->items[$key]; }
                return $this->missing($key);
            }
        }"#,
    );
    let [
        I::Fetch {
            dst,
            mode: FetchMode::Quiet,
            ..
        },
        I::JumpIfNull { value, target, .. },
        I::Return { src },
        ..,
    ] = &*f.instructions
    else {
        panic!("{:?}", f.instructions)
    };
    assert_eq!(dst, value);
    assert_eq!(dst, src);
    assert_eq!(f.instructions[target.index()], I::Clear { reg: *dst });
    let [site] = &*f.method_sites else {
        panic!("missing method site")
    };
    assert!(matches!(
        f.instructions[site.after.index()],
        I::Return { .. }
    ));
}

#[test]
fn observable_or_different_lookups_still_read_twice() {
    let source = r#"<?php
        final class Map {
            public array $items;
            function find(string $key) {
                if (isset($this->items[$key])) { return $this->items[$key]; }
                return null;
            }
        }"#;
    for (from, to) in [
        ("final class", "class"),
        ("public array", "public"),
        ("public array", "public array|ArrayAccess"),
        ("$items;", "$items { get => []; }"),
        (
            "public array",
            "function __iSSet($name) {return true;} public array",
        ),
        ("string $key", "float $key"),
        ("string $key", "string &$key"),
        ("function find", "function &find"),
        ("return $this->items[$key]", "return $this->items['other']"),
        ("if (isset", "again: if (isset"),
    ] {
        let mut case = source.replace(from, to);
        if to.starts_with("again:") {
            case = case.replace("return null;", "$key = []; goto again;");
        }
        let f = method(&case);
        assert!(
            f.instructions.iter().any(|op| matches!(
                op,
                I::Fetch {
                    mode: FetchMode::Isset,
                    ..
                }
            )),
            "{case}"
        );
    }
}

#[test]
fn method_literals_share_scratch_space_across_calls_but_not_within_a_call() {
    let unit = phera_compiler::compile(
        r#"<?php
        function f($repo) {
            $repo->read("one", "two", "three");
            $repo->read("four", "five");
            $repo->read("six", "seven", "eight");
        }"#,
        "test.php",
    )
    .unwrap();
    let f = &unit.functions[0];
    let slots = |index: usize| {
        f.site_arguments[f.method_sites[index].argument_range()]
            .iter()
            .map(|arg| arg.register())
            .collect::<Vec<_>>()
    };
    let first = slots(0);
    assert_ne!(first[0], first[1]);
    assert_ne!(first[0], first[2]);
    assert_ne!(first[1], first[2]);
    assert_eq!(first[1], slots(1)[1]);
    assert_eq!(first[1..], slots(2)[1..]);
}

#[test]
fn literal_arms_write_the_same_destination_after_a_guarded_native_condition() {
    let natives = NativeFunctions {
        lookup: &|name| {
            (name == "str_starts_with").then_some(NativeFunction::Direct {
                positional: 2,
                by_reference: 0,
            })
        },
        parameters: &|_| vec![],
        fold_string_call: &|_, _| None,
        class_constant: &|_, _| None,
    };
    let unit = phera_compiler::compile_bytes_with_natives(
        br#"<?php namespace Site;
            function f($name) { $n = str_starts_with($name, 'pre') ? 3 : 7; return $n; }"#,
        "test.php",
        &natives,
    )
    .unwrap();
    let code = &unit.functions[0].instructions;
    assert!(code.iter().any(|op| matches!(op, I::GuardBuiltin { .. })));
    assert!(
        code.iter()
            .any(|op| matches!(op, I::CallNativeDirect { .. }))
    );
    assert!(code.iter().any(|op| matches!(op, I::InitCall { .. })));
    let loads: Vec<_> = code
        .iter()
        .filter_map(|op| match op {
            I::LoadInt { dst, value: 3 | 7 } => Some(dst),
            _ => None,
        })
        .collect();
    assert_eq!(loads.len(), 2);
    assert_eq!(loads[0], loads[1]);
}

#[test]
fn guarded_literals_go_straight_to_the_call_window_before_boolean_casts() {
    let natives = NativeFunctions {
        lookup: &|name| {
            Some(NativeFunction::Direct {
                positional: match name {
                    "str_starts_with" => 2,
                    "in_array" => 3,
                    _ => return None,
                },
                by_reference: 0,
            })
        },
        parameters: &|_| vec![],
        fold_string_call: &|_, _| None,
        class_constant: &|_, _| None,
    };
    let unit = phera_compiler::compile_bytes_with_natives(
        br#"<?php namespace App;
            function f($path,$map) {
                return str_starts_with($path,'/') && in_array($path, $map, true);
            }"#,
        "test.php",
        &natives,
    )
    .unwrap();
    let code = &unit.functions[0].instructions;
    let mut arms = code.iter().enumerate().filter_map(|(pc, op)| {
        let I::GuardBuiltin { call, .. } = op else {
            return None;
        };
        assert!(matches!(code[call.index()], I::InitCall { .. }));
        Some(&code[pc + 1..call.index()])
    });
    let Some(
        [
            I::Move { .. },
            I::LoadConst { dst, .. },
            I::CallNativeDirect { args, count: 2, .. },
            ..,
        ],
    ) = arms.next()
    else {
        panic!("{code:?}");
    };
    assert_eq!(dst.index(), args.index() + 1);
    let Some(
        [
            I::Move { .. },
            I::Move { .. },
            I::LoadBool { dst, value: true },
            I::CallNativeDirect { args, count: 3, .. },
            ..,
        ],
    ) = arms.next()
    else {
        panic!("{code:?}");
    };
    assert_eq!(dst.index(), args.index() + 2);
}
