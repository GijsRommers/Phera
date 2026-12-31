//! Compiler entry-point and name-resolution regression checks.

use phera_bytecode::Reg;

use super::compile;

#[test]
fn scalar_loads_use_immediates_after_folding_literal_readers() {
    use phera_bytecode::{Constant, Instruction as I};

    let unit = compile(
        "<?php function probe() { echo true, false; return null; } $value = false;",
        "test.php",
    )
    .expect("valid PHP");
    let code = &unit.functions[0].instructions;
    assert!(
        code.iter()
            .any(|i| matches!(i, I::LoadBool { value: true, .. }))
    );
    assert!(
        code.iter()
            .any(|i| matches!(i, I::LoadBool { value: false, .. }))
    );
    assert!(code.iter().any(|i| matches!(i, I::LoadNull { .. })));
    assert!(code.iter().all(|i| !matches!(i, I::LoadConst { .. })));
    assert!(unit.main.instructions.iter().any(|i| {
        matches!(i, I::AssignConst { constant, .. }
            if unit.constants[constant.index()] == Constant::Bool(false))
    }));
}

#[test]
fn tiny_caller_stack() {
    std::thread::Builder::new()
        .stack_size(64 * 1024)
        .spawn(|| {
            let compiler = compile("<?php echo 42;", "test.php").expect("valid PHP");
            assert!(compiler.main.dynamic_scope);
        })
        .expect("thread")
        .join()
        .expect("join");
}

#[test]
fn namespace_fallback_and_import() {
    let compiler = compile(
        "<?php namespace App; use function Util\\f as g; g();f();",
        "test.php",
    )
    .expect("valid PHP");
    assert!(
        compiler
            .symbols
            .iter()
            .any(|symbol| symbol.name == "util\\f")
    );
    assert!(
        compiler
            .symbols
            .iter()
            .any(|symbol| symbol.name == "app\\f" && symbol.fallback.as_deref() == Some("f"))
    );
}

#[test]
fn locals_precede_temporaries() {
    let compiler = compile("<?php $a=1;$b=2;echo $a+$b;", "test.php").expect("valid PHP");
    assert_eq!(
        compiler
            .main
            .locals
            .iter()
            .map(|name| compiler.names[name.index()].as_str())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
    assert!(matches!(
        compiler.main.instructions.get(1),
        Some(phera_bytecode::Instruction::Assign { local: Reg(0), .. })
    ));
}

/// The public listing must expose property steps and static roots in one path vocabulary.
#[test]
fn class_paths_have_a_golden_listing() {
    let source = "<?php class Counter {public $value=0;public static $total=0;function tick(){$this->value=1;self::$total++;}}\n";
    let unit = compile(source, "class-paths.php").unwrap();
    assert_eq!(
        unit.to_string(),
        include_str!("../../../tests/fixtures/classes/m3b-path-listing.txt")
    );
}

/// Captures, arrows and first-class callables keep a readable, stable bytecode contract.
#[test]
fn closures_have_a_golden_listing() {
    let source = include_str!("../../../tests/fixtures/closures/bytecode.php");
    let unit = compile(source, "closure-listing.php").unwrap();
    assert_eq!(
        unit.to_string(),
        include_str!("../../../tests/fixtures/closures/bytecode.txt")
    );
}

/// `self::K` in a method is the literal written above it, also as an element
/// that `in_array()` looks for. Everything that another class, a warning or a
/// later declaration can change is still read at run time.
#[test]
fn own_literal_constants_are_part_of_the_code() {
    use phera_bytecode::Instruction as I;
    let source = r#"<?php class C { const K = 'k'; const N = 1 | 2; const L = [1];
            #[\Deprecated] const OLD = 1;
            function own($v) { return [self::K, C::N, \in_array($v, [self::K, self::N], true)]; }
            function general() { return [static::K, self::L, self::OLD, self::LATE]; }
            function closure() { return function () { return self::K; }; }
            const LATE = 1; }"#;
    let natives = crate::NativeFunctions {
        lookup: &|name| (name == "in_array").then_some(crate::NativeFunction::General),
        parameters: &|_| Vec::new(),
        fold_string_call: &|_, _| None,
        class_constant: &|_, _| None,
    };
    let unit = crate::compile_bytes_with_natives(source.as_bytes(), "own.php", &natives)
        .expect("valid PHP");
    let fetches = |name: &str| {
        let body = unit.functions.iter().find(|f| f.name.starts_with(name));
        let code = &body.unwrap_or_else(|| panic!("{name}")).instructions;
        let fetch = |i: &&I| {
            matches!(
                i,
                I::FetchNamedClassConstant { .. } | I::FetchClassConstant { .. }
            )
        };
        let search = code.iter().any(|i| matches!(i, I::InLiteralArray { .. }));
        (code.iter().filter(fetch).count(), search)
    };
    assert_eq!(fetches("C::own"), (0, true));
    assert_eq!(fetches("C::general"), (4, false));
    assert_eq!(fetches("{closure:"), (1, false));
}

/// `self::K` / `parent::K` in a method of a named class compile to the named
/// form with the resolved class, like `C::K`; in a closure, an arrow function,
/// a trait, or a class without a parent they keep the general register form.
#[test]
fn relative_class_constants_in_methods_use_the_named_form() {
    let source = "<?php class P { const K = 1; }
        trait T { const K = 3; function t() { return self::K; } }
        class C extends P { const K = [2];
            function m() { return self::K + parent::K + static::K; }
            function c() { return function () { return self::K; }; }
            function a() { return fn () => parent::K; } }
        class N { function f() { return parent::K; } }";
    let unit = compile(source, "self-constants.php").expect("valid PHP");
    let class = unit.classes.iter().find(|c| c.name == "C").expect("C");
    let method = |name: &str| {
        let method = class
            .methods
            .iter()
            .find(|m| unit.names[m.name.index()] == name)
            .unwrap_or_else(|| panic!("method {name}"));
        &unit.functions[method.function.index()]
    };
    let named: Vec<&str> = method("m")
        .instructions
        .iter()
        .filter_map(|i| match i {
            phera_bytecode::Instruction::FetchNamedClassConstant { class, .. } => {
                Some(unit.symbols[class.index()].name.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(named, ["C", "P"], "self then parent use the resolved class");
    // `static::K` keeps the general register form.
    assert!(
        method("m")
            .instructions
            .iter()
            .any(|i| matches!(i, phera_bytecode::Instruction::FetchClassConstant { .. }))
    );
    // Closures, arrow functions, trait methods and a parentless class keep it too.
    for function in &unit.functions {
        let general = function
            .instructions
            .iter()
            .any(|i| matches!(i, phera_bytecode::Instruction::FetchClassConstant { .. }));
        let named = function.instructions.iter().any(|i| {
            matches!(
                i,
                phera_bytecode::Instruction::FetchNamedClassConstant { .. }
            )
        });
        let keep_general = function.name.starts_with("{closure:")
            || function.name == "T::t"
            || function.name == "N::f";
        if keep_general {
            assert!(
                general && !named,
                "{} keeps the general form",
                function.name
            );
        }
    }
}

/// The instructions of one compiled `f`, for the condition shapes below.
fn function_instructions(source: &str) -> Vec<phera_bytecode::Instruction> {
    let unit = compile(source, "conditions.php").expect("valid PHP");
    unit.functions
        .iter()
        .find(|function| function.name == "f")
        .expect("function f")
        .instructions
        .to_vec()
}

/// How many instructions of `code` match `kind`.
fn count(
    code: &[phera_bytecode::Instruction],
    kind: impl Fn(&phera_bytecode::Instruction) -> bool,
) -> usize {
    code.iter().filter(|instruction| kind(instruction)).count()
}

use phera_bytecode::{BinaryOp, Instruction};

#[test]
fn constant_arrays_are_interned_by_keys_and_float_bits() {
    use phera_bytecode::{Constant, ConstantKey};

    let unit = compile(
        "<?php function f() { return [['0' => [-0.0], '01' => [0.0]], ['0' => [-0.0], '01' => [0.0]]]; }
         function g() { return [['0' => [-0.0], '01' => [0.0]], ['0' => [-0.0], '01' => [0.0]]]; }
         function h() { return [1.5 => 'must keep the deprecation']; }",
        "arrays.php",
    )
    .expect("valid PHP");
    let load = |name| {
        let function = unit.functions.iter().find(|f| f.name == name).unwrap();
        assert_eq!(function.instructions.len(), 3);
        let Instruction::LoadConst { constant, .. } = function.instructions[0] else {
            panic!("expected a constant array load");
        };
        constant
    };
    let constant = load("f");
    assert_eq!(constant, load("g"));
    let Constant::Array(outer) = &unit.constants[constant.index()] else {
        panic!("expected an array");
    };
    let Constant::Array(inner) = &outer[0].1 else {
        panic!("expected a nested array");
    };
    assert_eq!(inner[0].0, ConstantKey::Int(0));
    assert_eq!(inner[1].0, ConstantKey::String(b"01".to_vec()));
    for (entry, expected) in inner.iter().zip([-0.0f64, 0.0]) {
        let Constant::Array(values) = &entry.1 else {
            panic!("expected a nested list");
        };
        let Constant::Float(value) = values[0].1 else {
            panic!("expected a float");
        };
        assert_eq!(value.to_bits(), expected.to_bits());
    }
    let dynamic = unit.functions.iter().find(|f| f.name == "h").unwrap();
    assert!(
        dynamic
            .instructions
            .iter()
            .any(|i| matches!(i, Instruction::ArraySet { .. }))
    );
}

#[test]
fn coalesce_path_uses_both_defined_index_locals() {
    use phera_bytecode::Step;

    let unit = compile(
        "<?php class C { function get($group, $key) { return $this->items[$group][$key] ?? 42; } }",
        "paths.php",
    )
    .expect("valid PHP");
    let function = unit.functions.iter().find(|f| f.name == "C::get").unwrap();
    let path = function
        .instructions
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::Fetch { path, .. } => Some(path),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        function.paths[path.index()].steps[1..],
        [Step::Index(Reg(0)), Step::Index(Reg(1))]
    );
    assert_eq!(
        count(&function.instructions, |i| matches!(
            i,
            Instruction::JumpIfNotNull { .. }
        )),
        1
    );
    assert_eq!(
        count(&function.instructions, |i| matches!(
            i,
            Instruction::Jump { .. } | Instruction::Move { .. }
        )),
        0
    );
}

/// `if ($a === $b)` is one compare-and-branch, with no temporary boolean.
#[test]
fn identical_condition_is_one_binary_branch() {
    let code = function_instructions(
        "<?php function f($a, $b) { if ($a === $b) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::BinaryBranch {
                op: BinaryOp::Identical,
                ..
            }
        )),
        1
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Binary { .. })), 0);
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        0
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Move { .. })), 0);
}

/// `if ($a !== null)` and `if (null === $a)` reuse the null test itself.
#[test]
fn null_conditions_reuse_the_null_jumps() {
    let code = function_instructions(
        "<?php function f($a) { if ($a !== null) { return 1; } if (null === $a) { return 2; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNull { .. })),
        1
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNotNull { .. })),
        1
    );
    // The implicit return uses `ReturnNull` directly; neither condition loads null.
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::LoadNull { .. })),
        0
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::ReturnNull)), 1);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Binary { .. })), 0);
}

/// A small integer literal rides inside the branch instruction, on either side.
#[test]
fn integer_literal_conditions_carry_the_literal() {
    let code = function_instructions(
        "<?php function f($a) { if ($a < 10) { return 1; } if (10 > $a) { return 2; } return 0; }",
    );
    let branches: Vec<_> = code
        .iter()
        .filter_map(|i| match i {
            Instruction::BinaryIntBranch { op, lhs, rhs, .. } => Some((*op, *lhs, *rhs)),
            _ => None,
        })
        .collect();
    assert_eq!(
        branches,
        [
            (BinaryOp::Less, phera_bytecode::Reg(0), 10),
            (BinaryOp::Less, phera_bytecode::Reg(0), 10)
        ],
        "`10 > $a` compares as `$a < 10`"
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Binary { .. })), 0);
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        0
    );
}

/// `if ($a)` and `if (!$a)` branch on the local itself: no Move, no Unary Not.
#[test]
fn plain_local_conditions_jump_on_the_local() {
    let code = function_instructions(
        "<?php function f($a) { if ($a) { return 1; } if (!$a) { return 2; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        1
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::JumpIf { .. })), 1);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Move { .. })), 0);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Unary { .. })), 0);
}

/// Loops rotate their condition to the bottom and use one branch per round.
#[test]
fn loop_conditions_are_one_branch_per_round() {
    let while_code =
        function_instructions("<?php function f($k, $n) { while ($k < $n) { $k++; } return $k; }");
    assert_eq!(
        count(&while_code, |i| matches!(
            i,
            Instruction::BinaryBranchIf {
                op: BinaryOp::Less,
                ..
            }
        )),
        1
    );
    assert_eq!(
        count(&while_code, |i| matches!(i, Instruction::Binary { .. })),
        0
    );
    let do_code = function_instructions(
        "<?php function f($k, $n) { do { $k++; } while ($k < $n); return $k; }",
    );
    assert_eq!(
        count(&do_code, |i| matches!(
            i,
            Instruction::BinaryBranchIf {
                op: BinaryOp::Less,
                ..
            }
        )),
        1
    );
    let for_code = function_instructions(
        "<?php function f($k, $n) { for ($k = 0; $k < $n; $k++) { } return $k; }",
    );
    assert_eq!(
        count(&for_code, |i| matches!(
            i,
            Instruction::BinaryBranchIf {
                op: BinaryOp::Less,
                ..
            }
        )),
        1
    );
    let literal_for = function_instructions(
        "<?php function f($k) { for ($k = 0; $k < 10; $k++) { } return $k; }",
    );
    assert_eq!(
        count(&literal_for, |i| matches!(
            i,
            Instruction::BinaryIntBranchIf {
                op: BinaryOp::Less,
                rhs: 10,
                ..
            }
        )),
        1
    );
}

/// A ternary's condition branches directly into its two arms.
#[test]
fn ternary_condition_branches_directly() {
    let code = function_instructions("<?php function f($a, $b) { return $a === $b ? 1 : 2; }");
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::BinaryBranch {
                op: BinaryOp::Identical,
                ..
            }
        )),
        1
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Binary { .. })), 0);
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        0
    );
}

/// `&&` and `||` in a condition are jumps per operand, with no boolean value.
#[test]
fn short_circuit_conditions_are_plain_jumps() {
    let code = function_instructions(
        "<?php function f($a, $b, $c) { if ($a && $b || $c) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        2
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::JumpIf { .. })), 1);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Unary { .. })), 0);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Move { .. })), 0);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Binary { .. })), 0);
}

/// A comparison whose value is used still compiles to `Binary`.
#[test]
fn comparison_as_a_value_keeps_binary() {
    let code = function_instructions("<?php function f($a, $b) { return $a === $b; }");
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::Binary {
                op: BinaryOp::Identical,
                ..
            }
        )),
        1
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::BinaryBranch { .. })),
        0
    );
}

/// `if ($o instanceof C)` is one branch instruction, no boolean temporary.
#[test]
fn instanceof_condition_is_one_branch() {
    let code = function_instructions(
        "<?php class C {} function f($o) { if ($o instanceof C) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::InstanceOfBranch { .. })),
        1
    );
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::InstanceOfBranchIf { .. }
        )),
        0
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::InstanceOf { .. })),
        0
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        0
    );
    let negated = function_instructions(
        "<?php class C {} function f($o) { if (!($o instanceof C)) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&negated, |i| matches!(
            i,
            Instruction::InstanceOfBranchIf { .. }
        )),
        1
    );
    let dynamic = function_instructions(
        "<?php function f($o, $c) { if ($o instanceof $c) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&dynamic, |i| matches!(
            i,
            Instruction::DynamicInstanceOfBranch { .. }
        )),
        1
    );
}

/// `if (isset($x))` branches on the quiet isset read directly.
#[test]
fn isset_condition_branches_on_the_read() {
    let code = function_instructions(
        "<?php function f($a) { if (isset($a['k'])) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNull { .. })),
        1
    );
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        0
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Unary { .. })), 0);
    let negated = function_instructions(
        "<?php function f($a) { if (!isset($a['k'])) { return 1; } return 0; }",
    );
    assert_eq!(
        count(&negated, |i| matches!(i, Instruction::JumpIfNotNull { .. })),
        1
    );
}

/// `if (empty($x))` reads emptiness and jumps on the inverted truthiness.
#[test]
fn empty_condition_has_no_not() {
    let code = function_instructions(
        "<?php function f($a) { if (empty($a['k'])) { return 1; } return 0; }",
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::JumpIf { .. })), 1);
    assert_eq!(count(&code, |i| matches!(i, Instruction::Unary { .. })), 0);
}

/// `if ($a ?? $b)` decides on the left when set, else compiles the right.
#[test]
fn coalesce_condition_branches_on_the_left() {
    let code =
        function_instructions("<?php function f($a, $b) { if ($a ?? $b) { return 1; } return 0; }");
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNull { .. })),
        1
    );
    // One truthiness jump for the left when set, one for the right side.
    assert_eq!(
        count(&code, |i| matches!(i, Instruction::JumpIfNot { .. })),
        2
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Unary { .. })), 0);
}

/// `foreach ($a as $k => $v)` with plain locals writes key and value straight
/// into their own registers: no Assign after IterNextKeyed.
#[test]
fn foreach_writes_into_local_registers() {
    let code =
        function_instructions("<?php function f($a) { foreach ($a as $k => $v) { echo $v; } }");
    // $a, $v, $k are the locals prefix (r0..r2); key and value land in it.
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::IterNextKeyed { key, value, .. }
                if key.index() < 3 && value.index() < 3 && key != value
        )),
        1
    );
    assert_eq!(count(&code, |i| matches!(i, Instruction::Assign { .. })), 0);
    let unkeyed = function_instructions("<?php function f($a) { foreach ($a as $v) { echo $v; } }");
    assert_eq!(
        count(&unkeyed, |i| matches!(
            i,
            Instruction::IterNext { value, .. } if value.index() < 2
        )),
        1
    );
    assert_eq!(
        count(&unkeyed, |i| matches!(i, Instruction::Assign { .. })),
        0
    );
}

/// `if (cond) continue;` is the condition's own branch to the loop edge.
#[test]
fn guarded_continue_is_one_branch() {
    let code = function_instructions(
        "<?php function f($a) { foreach ($a as $v) { if ($v > 1) continue; echo $v; } }",
    );
    assert_eq!(
        count(&code, |i| matches!(
            i,
            Instruction::BinaryIntBranchIf { .. }
        )),
        1
    );
    // One jump per round: the loop's back edge. No extra jump for the continue.
    assert_eq!(count(&code, |i| matches!(i, Instruction::Jump { .. })), 1);
}

/// A key that is a plain local is written straight only when the value is:
/// with `[$x, $y]` or `$o->p` as the value, the key keeps its temporary and
/// is assigned after the value, as PHP writes the value first.
#[test]
fn foreach_key_waits_for_a_value_that_is_assigned_afterwards() {
    for source in [
        "<?php function f($a) { foreach ($a as $k => [$x, $y]) { echo $k; } }",
        "<?php function f($a, $o) { foreach ($a as $k => $o->p) { echo $k; } }",
    ] {
        let unit = compile(source, "conditions.php").expect("valid PHP");
        let function = unit
            .functions
            .iter()
            .find(|function| function.name == "f")
            .expect("function f");
        let (code, locals) = (&function.instructions, function.locals.len());
        assert_eq!(
            count(code, |i| matches!(
                i,
                Instruction::IterNextKeyed { key, .. } if key.index() < locals
            )),
            0,
            "{source}"
        );
    }
}

#[test]
fn discarded_local_compounds_skip_result_snapshots_even_with_handlers() {
    use phera_bytecode::Instruction as I;
    let unit = compile(
        "<?php
        function append($s, $piece) { try { $s .= $piece; } finally { echo $s; } }
        function consume($s, $piece) { try { echo ($s .= $piece); } finally { echo $s; } }",
        "compound.php",
    )
    .expect("valid PHP");
    for (name, used) in [("append", false), ("consume", true)] {
        let f = unit.functions.iter().find(|f| f.name == name).unwrap();
        let pair = f
            .instructions
            .windows(2)
            .find(|pair| matches!(pair[0], I::AssignOp { .. }))
            .unwrap();
        assert_eq!(matches!(pair[1], I::Move { src: Reg(0), .. }), used);
        // A later peephole could remove the move but leave a dead slot in
        // the handler. No temporary should be allocated in the first place.
        if !used {
            assert!(f.handlers[0].cleanup.is_empty());
        }
    }
}

/// Whether each dynamic call of the function matching `name` reads its
/// callee from a variable, in order.
fn callees_in_variables(source: &str, name: impl Fn(&str) -> bool) -> Vec<bool> {
    let unit = compile(source, "callees.php").expect("valid PHP");
    let function = unit
        .functions
        .iter()
        .chain([&unit.main])
        .find(|function| name(&function.name))
        .expect("the function");
    function
        .instructions
        .iter()
        .filter_map(|instruction| match instruction {
            Instruction::InitDynamicCall { callee } => Some(callee.index() < function.locals.len()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_closure_no_argument_can_change_is_called_from_its_variable() {
    for (body, expected) in [
        ("return $f($x);", vec![true]),
        ("return $f($f(1), $x ? strlen($x) : 2);", vec![true, true]),
        ("if ($f($x)) { $f = 1; } return $x;", vec![true]),
        ("while ($f($x)) { $f = $x; }", vec![true]),
        ("return $f(...);", vec![true]),
        ("return $f($f = null);", vec![false]),
        ("return $f($x, $x && ($f = null));", vec![false]),
        ("return $f(g($f = 1));", vec![false]),
        ("$r = &$f; return $f($x);", vec![false]),
        ("global $f; return $f($x);", vec![false]),
        ("static $f; return $f($x);", vec![false]),
        ("$n = 'f'; $$n = 1; return $f($x);", vec![false]),
        ("extract($x); return $f($x);", vec![false]),
        ("return ($x ?: $f)($x);", vec![false]),
        ("return $f->p[0]($x);", vec![false]),
    ] {
        let source = format!("<?php function f($f, $x) {{ {body} }}");
        assert_eq!(
            callees_in_variables(&source, |name| name == "f"),
            expected,
            "{body}"
        );
    }
    let by_reference = "<?php function f(&$f) { return $f(1); }";
    assert_eq!(
        callees_in_variables(by_reference, |name| name == "f"),
        [false]
    );
    assert_eq!(callees_in_variables("<?php $f(1);", |_| true), [false]);
}

#[test]
fn a_captured_closure_is_called_from_its_variable_unless_it_is_a_reference() {
    for (closure, expected) in [
        ("function ($r) use ($next) { return $next($r); }", true),
        (
            "function ($r) use (&$other, $next) { return $next($r); }",
            true,
        ),
        (
            "function ($r) use ($other, &$next) { return $next($r); }",
            false,
        ),
        ("fn ($r) => $next($r)", true),
    ] {
        let source = format!("<?php function f($next, $other) {{ return {closure}; }}");
        assert_eq!(
            callees_in_variables(&source, |name| name.starts_with("{closure:")),
            [expected],
            "{closure}"
        );
    }
}
