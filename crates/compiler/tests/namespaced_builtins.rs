//! The instruction shapes of unqualified built-in calls in a namespace and
//! of `is_null(...)` as a condition.

use phera_bytecode::{BuiltinUnary, Instruction, TypeMask};
use phera_compiler::{NativeFunction, NativeFunctions};

/// Every name but those of the test's own functions.
fn is_native(name: &str) -> bool {
    name != "f" && !name.contains('\\')
}

/// The instructions of function `f` in `source`, compiled with every native
/// function enabled.
fn function_instructions(source: &str) -> Vec<Instruction> {
    function(source).instructions.to_vec()
}

fn function(source: &str) -> phera_bytecode::Function {
    let lookup = |name: &str| is_native(name).then_some(NativeFunction::General);
    let fold = |_: &str, _: &[u8]| None;
    let natives = NativeFunctions {
        lookup: &lookup,
        parameters: &|_| Vec::new(),
        fold_string_call: &fold,
        class_constant: &|_, _| None,
    };
    let unit = phera_compiler::compile_bytes_with_natives(source.as_bytes(), "test.php", &natives)
        .expect("valid PHP");
    unit.functions
        .into_iter()
        .find(|function| function.name.ends_with('f'))
        .expect("function f")
}

/// The kind of each instruction, for comparing shapes.
fn kinds(code: &[Instruction]) -> Vec<&'static str> {
    code.iter()
        .map(|instruction| match instruction {
            Instruction::GuardBuiltin { .. } => "GuardBuiltin",
            Instruction::BuiltinUnary { .. } => "BuiltinUnary",
            Instruction::NamespacedBuiltin { .. } => "NamespacedBuiltin",
            Instruction::Jump { .. } => "Jump",
            Instruction::JumpIfNull { .. } => "JumpIfNull",
            Instruction::JumpIfNotNull { .. } => "JumpIfNotNull",
            Instruction::JumpIf { .. } => "JumpIf",
            Instruction::JumpIfNot { .. } => "JumpIfNot",
            Instruction::InitCall { .. } => "InitCall",
            Instruction::SendLocal { .. } => "SendLocal",
            Instruction::Call { .. } => "Call",
            Instruction::Move { .. } => "Move",
            Instruction::Clear { .. } => "Clear",
            Instruction::Return { .. } => "Return",
            Instruction::LoadInt { .. } => "LoadInt",
            Instruction::LoadConst { .. } => "LoadConst",
            _ => "other",
        })
        .collect()
}

/// `is_null($x)` in a namespace: the guard, the built-in (whose failure is
/// raised as from a call), and the general call after them.
#[test]
fn a_namespaced_builtin_call_is_guarded_with_the_general_call_after_it() {
    let code = function_instructions("<?php namespace App; function f($x) { return is_null($x); }");
    assert_eq!(
        kinds(&code)[..7],
        [
            "GuardBuiltin",
            "NamespacedBuiltin",
            "Jump",
            "InitCall",
            "SendLocal",
            "Call",
            "Return"
        ]
    );
    assert!(code.iter().any(|instruction| matches!(
        instruction,
        Instruction::NamespacedBuiltin {
            op: BuiltinUnary::TypeCheck(TypeMask::NULL),
            ..
        }
    )));
}

/// The guard jumps to the general call when the namespace declares the
/// function: the instruction after the built-in's `Jump`.
#[test]
fn the_guard_jumps_to_the_general_call() {
    let code = function_instructions("<?php namespace App; function f($x) { return strlen($x); }");
    let Instruction::GuardBuiltin { call, .. } = code[0] else {
        panic!("a guard first: {code:?}");
    };
    assert!(matches!(code[call.index()], Instruction::InitCall { .. }));
}

/// In global code, and after `use function`, there is no guard.
#[test]
fn global_and_imported_calls_have_no_guard() {
    for source in [
        "<?php function f($x) { return is_null($x); }",
        "<?php namespace App; function f($x) { return \\is_null($x); }",
        "<?php namespace App; use function is_null; function f($x) { return is_null($x); }",
    ] {
        let code = function_instructions(source);
        assert_eq!(kinds(&code)[..2], ["BuiltinUnary", "Return"], "{source}");
    }
}

#[test]
fn nested_builtins_consume_the_first_private_temporary() {
    let f = function("<?php function f() { return strlen(strtolower(text())); }");
    let [
        Instruction::InitCall { .. },
        Instruction::Call { dst: value, .. },
        Instruction::BuiltinUnary {
            op: BuiltinUnary::StrToLower,
            src: a,
            dst: b,
        },
        Instruction::BuiltinUnary {
            op: BuiltinUnary::Strlen,
            src: c,
            dst: d,
        },
        Instruction::Return { src: result },
        Instruction::ReturnNull,
    ] = &*f.instructions
    else {
        panic!("{:?}", f.instructions);
    };
    assert_eq!([a, b, c, d, result], [value; 5]);
    assert_eq!(f.registers, 1);
}

#[test]
fn unary_results_never_replace_a_local_even_on_its_first_use() {
    for params in ["", "$x", "&$x"] {
        let f = function(&format!(
            "<?php function f({params}) {{ return is_string($x); }}"
        ));
        assert!(matches!(
            f.instructions[0],
            Instruction::BuiltinUnary { dst, src, .. }
                if src.index() == 0 && dst.index() >= f.locals.len()
        ));
    }
}

/// Arguments that keep the general call alone: named, spread, two of them
/// and none.
#[test]
fn other_argument_forms_keep_the_general_call() {
    for call in [
        "is_null(value: $x)",
        "is_null(...$x)",
        "count($x, 1)",
        "is_null()",
    ] {
        let code = function_instructions(&format!(
            "<?php namespace App; function f($x) {{ return {call}; }}"
        ));
        assert!(
            !kinds(&code).contains(&"GuardBuiltin"),
            "{call}: {:?}",
            kinds(&code)
        );
    }
}

#[test]
fn guarded_arguments_walk_calls_branches_and_dynamic_members() {
    for argument in [
        "$o->get($x ? 'yes' : 'no')",
        "$o?->{$x}()",
        "$o?->{$x}",
        "Foo::{$x}(isset($o->value), empty($x))",
        "(string) (value() ?? 'fallback')",
    ] {
        let code = function_instructions(&format!(
            "<?php namespace App; function f($o, $x) {{ return strlen({argument}); }}"
        ));
        assert_eq!(kinds(&code)[0], "GuardBuiltin", "{argument}: {code:?}");
    }
}

/// Both forms of the call create closures of one function: its body is
/// compiled once.
#[test]
fn a_closure_argument_is_compiled_once() {
    for argument in [
        "fn () => 1",
        "function () use ($o) { return fn () => $o; }",
        "$o->get(fn () => 1)",
        "$o->get(foo(...))",
    ] {
        let source =
            format!("<?php namespace App; function f($o) {{ return is_null({argument}); }}");
        let code = function_instructions(&source);
        assert_eq!(kinds(&code)[0], "GuardBuiltin", "{argument}: {code:?}");
        let made: Vec<_> = code
            .iter()
            .filter_map(|instruction| match instruction {
                Instruction::MakeClosure { function, .. } => Some(*function),
                _ => None,
            })
            .collect();
        assert!(
            made.windows(2).all(|pair| pair[0] == pair[1]),
            "{argument}: {code:?}"
        );
        let expected = if argument.contains("foo") { 0 } else { 2 };
        assert_eq!(made.len(), expected, "{argument}: {code:?}");
    }
}

#[test]
fn declarations_and_large_argument_trees_stay_on_the_general_path() {
    for argument in [
        "$o->get(new class {})".to_owned(),
        "$o->get(include 'file.php')".to_owned(),
        "$o->get(eval('return 1;'))".to_owned(),
        "1 + ".repeat(32) + "$o",
    ] {
        let code = function_instructions(&format!(
            "<?php namespace App; function f($o) {{ return strlen({argument}); }}"
        ));
        assert_eq!(kinds(&code)[0], "InitCall", "{argument}: {code:?}");
    }
}

/// `if (is_null($x))` branches on the null test, in global code with no
/// boolean in between.
#[test]
fn is_null_as_a_condition_is_the_null_jump() {
    let code =
        function_instructions("<?php function f($x) { if (is_null($x)) { return 1; } return 2; }");
    assert_eq!(kinds(&code)[0], "JumpIfNotNull");
    assert!(!kinds(&code).contains(&"BuiltinUnary"));
}

/// In a namespace the guard stands in front of the null jump, and the
/// general call branches on its result: `if (!is_null($x))` leaves for the
/// `else` when the value is null, or when the call's result is truthy.
#[test]
fn a_namespaced_is_null_condition_is_guarded() {
    let code = function_instructions(
        "<?php namespace App; function f($x) { if (!is_null($x)) { return 1; } return 2; }",
    );
    assert_eq!(
        kinds(&code)[..7],
        [
            "GuardBuiltin",
            "JumpIfNull",
            "Jump",
            "InitCall",
            "SendLocal",
            "Call",
            "JumpIf"
        ]
    );
}

/// Unqualified calls to direct native functions in a namespace are guarded and
/// lowered to `CallNativeDirect` (or `ArrayKeyExists` / `InLiteralArray`) on
/// the fast branch, keeping the general call on the fallback branch.
#[test]
fn namespaced_direct_native_calls_are_guarded() {
    let lookup = |name: &str| match name {
        "strpos" => Some(NativeFunction::Direct {
            positional: 3,
            by_reference: 0,
        }),
        "in_array" => Some(NativeFunction::Direct {
            positional: 3,
            by_reference: 0,
        }),
        "array_key_exists" => Some(NativeFunction::Direct {
            positional: 2,
            by_reference: 0,
        }),
        _ => is_native(name).then_some(NativeFunction::General),
    };
    let fold = |_: &str, _: &[u8]| None;
    let natives = NativeFunctions {
        lookup: &lookup,
        parameters: &|_| Vec::new(),
        fold_string_call: &fold,
        class_constant: &|_, _| None,
    };

    let unit = phera_compiler::compile_bytes_with_natives(
        b"<?php namespace App; function f($a, $b) { return strpos($a, $b); }",
        "test.php",
        &natives,
    )
    .expect("valid PHP");
    let code = &unit
        .functions
        .iter()
        .find(|f| f.name.ends_with('f'))
        .expect("f")
        .instructions;
    assert!(matches!(code[0], Instruction::GuardBuiltin { .. }));
    let [Instruction::GuardBuiltin { call, .. }, ..] = code.as_ref() else {
        panic!("expected guarded native call: {code:?}");
    };
    let fast = &code[1..call.index()];
    let destination = fast
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::CallNativeDirect { dst, .. } => Some(*dst),
            _ => None,
        })
        .expect("fast native call");
    assert!(matches!(fast.last(), Some(Instruction::Jump { target })
        if matches!(code[target.index()], Instruction::Return { src } if src == destination)));
    assert!(
        code.iter()
            .any(|i| matches!(i, Instruction::InitCall { .. }))
    );

    let unit = phera_compiler::compile_bytes_with_natives(
        b"<?php namespace App; function f($x) { return in_array($x, ['a', 'b'], true); }",
        "test.php",
        &natives,
    )
    .expect("valid PHP");
    let code = &unit
        .functions
        .iter()
        .find(|f| f.name.ends_with('f'))
        .expect("f")
        .instructions;
    assert!(matches!(code[0], Instruction::GuardBuiltin { .. }));
    assert!(
        code.iter()
            .any(|i| matches!(i, Instruction::InLiteralArray { .. }))
    );
    assert_shared_result(code);

    let unit = phera_compiler::compile_bytes_with_natives(
        b"<?php namespace App; function f($k, $a) { return array_key_exists($k, $a); }",
        "test.php",
        &natives,
    )
    .expect("valid PHP");
    let code = &unit
        .functions
        .iter()
        .find(|f| f.name.ends_with('f'))
        .expect("f")
        .instructions;
    assert!(matches!(code[0], Instruction::GuardBuiltin { .. }));
    assert!(
        code.iter()
            .any(|i| matches!(i, Instruction::ArrayKeyExists { .. }))
    );
    assert_shared_result(code);
}

#[test]
fn loop_falls_through_both_global_calls_and_rejoins_after_each_override() {
    use Instruction as I;
    let code = function_instructions(
        "<?php namespace App; function f($x, $n) {
            for ($i = 0; $i < $n; ++$i) {
                $a = is_null($x);
                $b = is_string($x);
            }
            return $a || $b;
        }",
    );
    let last_return = code
        .iter()
        .rposition(|op| matches!(op, I::Return { .. } | I::ReturnNull))
        .unwrap();
    let mut guards = 0;
    for (pc, op) in code.iter().enumerate() {
        let I::GuardBuiltin { function, call } = *op else {
            continue;
        };
        guards += 1;
        let slow = call.index();
        if !phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
            assert!(matches!(code[slow - 1], I::Jump { target } if target.index() > slow));
            continue;
        }
        assert!(slow > last_return, "{code:?}");
        assert_eq!(code[slow], I::InitCall { function });
        let join = code[slow..]
            .iter()
            .find_map(|op| match op {
                I::Jump { target } => Some(target.index()),
                _ => None,
            })
            .expect("override returns to the loop");
        assert!((pc + 2..=last_return).contains(&join));
        assert!(
            !code[pc + 1..join]
                .iter()
                .any(|op| matches!(op, I::Jump { .. }))
        );
    }
    assert_eq!(guards, 2);
}

#[test]
fn protected_override_stays_in_its_try_region() {
    use Instruction as I;
    let code = function_instructions(
        "<?php namespace App; function f($x, $n) {
            while ($n--) {
                try { $a = is_null($x); } catch (\\Throwable $e) { return false; }
            }
            return $a;
        }",
    );
    let call = code
        .iter()
        .find_map(|op| match op {
            I::GuardBuiltin { call, .. } => Some(call.index()),
            _ => None,
        })
        .unwrap();
    assert!(matches!(code[call - 1], I::Jump { target } if target.index() > call));
}

#[test]
fn moved_calls_keep_their_lines_and_leave_later_method_and_handler_targets_intact() {
    use Instruction as I;
    let f = function(
        "<?php namespace App;
        function f($items, $reporter) {
            foreach ($items as $item) {
                $flag = is_null($item);
                $reporter->show($flag);
                try {
                    $reporter->check();
                } catch (\\Throwable $e) {
                    return false;
                }
            }
            return true;
        }",
    );
    let code = &f.instructions;
    let slow = code
        .iter()
        .find_map(|op| match op {
            I::GuardBuiltin { call, .. } => Some(call.index()),
            _ => None,
        })
        .unwrap();
    assert!(matches!(code[slow], I::InitCall { .. }));
    assert_eq!(f.lines.len(), code.len());
    assert_eq!(f.lines[slow], 4);
    let hot_end = if phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
        assert_eq!(f.lines.last(), Some(&4));
        slow
    } else {
        code.len()
    };
    assert_eq!(f.method_sites.len(), 2);
    for site in &f.method_sites {
        assert!(site.after.index() < hot_end);
        assert!(matches!(code[site.after.index() - 1], I::Call { .. }));
    }
    let h = &f.handlers[0];
    assert_eq!(f.lines[h.start.index()], 7);
    assert!(
        matches!(code[h.catch.unwrap().index()], I::InstanceOfBranchIf { src, target, .. } if src == h.exception && target.index() < hot_end)
    );
    assert!(h.start.index() < h.end.index() && h.end.index() <= hot_end);
}

#[test]
fn guarded_unary_builtins_consume_nested_call_results_but_never_locals() {
    use Instruction as I;
    for name in ["strlen", "is_array", "count", "strtolower"] {
        let code = function_instructions(&format!(
            "<?php namespace App; function f($repo) {{ return {name}($repo->get('key')); }}"
        ));
        let I::GuardBuiltin { call, .. } = code[0] else {
            panic!("{name} {code:?}")
        };
        let [
            ..,
            I::Call { dst: result, .. },
            I::NamespacedBuiltin { dst, src, .. },
            I::Jump { target },
        ] = &code[..call.index()]
        else {
            panic!("{name} {code:?}")
        };
        assert_eq!(src, result);
        assert_eq!(dst, src);
        assert_eq!(code[target.index()], I::Return { src: *dst });
    }
    for params in ["$value", ""] {
        let code = function_instructions(&format!(
            "<?php namespace App; function f({params}) {{ echo is_string($value); return $value; }}"
        ));
        assert!(
            code.iter()
                .any(|op| matches!(op, I::NamespacedBuiltin { dst, src, .. } if dst != src)),
            "{code:?}"
        );
    }
}

fn assert_shared_result(code: &[Instruction]) {
    use Instruction as I;
    let [
        I::GuardBuiltin { call, .. },
        I::ArrayKeyExists { dst, .. } | I::InLiteralArray { dst, .. },
        I::Jump { target },
        I::InitCall { .. },
        ..,
    ] = code
    else {
        panic!("{code:?}")
    };
    assert_eq!(call.index(), 3);
    assert!(matches!(code[target.index() - 1], I::Call {dst: result, ..} if result == *dst));
    assert_eq!(code[target.index()], I::Return { src: *dst });
}

/// `strlen("$x.name")` in a namespace: an interpolated string is an argument
/// like any other, so the call has both forms.
#[test]
fn an_interpolated_argument_keeps_the_guarded_form() {
    for argument in ["\"$x.name\"", "\"{$x->a}-{$x[1]}\"", "\"{$x->text('a')}!\""] {
        let source =
            format!("<?php namespace App; function f($x) {{ return strlen({argument}); }}");
        let kinds = kinds(&function_instructions(&source));
        assert_eq!(kinds[0], "GuardBuiltin", "{argument}");
        assert!(kinds.contains(&"NamespacedBuiltin"), "{argument}");
    }
}
