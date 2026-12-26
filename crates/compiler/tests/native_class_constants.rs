//! Constants of built-in classes are literals in the code.

use phera_bytecode::{Constant, Instruction};
use phera_compiler::NativeFunctions;

/// The instructions of `function f` in `source`, where `PDO::FETCH_NUM` is
/// built in.
fn body(source: &str) -> Vec<Instruction> {
    let natives = NativeFunctions {
        lookup: &|_| None,
        parameters: &|_| Vec::new(),
        fold_string_call: &|_, _| None,
        class_constant: &|class, name| {
            (class.eq_ignore_ascii_case("PDO") && name == "FETCH_NUM").then_some(Constant::Int(3))
        },
    };
    phera_compiler::compile_bytes_with_natives(source.as_bytes(), "test.php", &natives)
        .expect("valid PHP")
        .functions
        .into_iter()
        .find(|function| function.name.ends_with('f'))
        .expect("function f")
        .instructions
        .to_vec()
}

fn reads_constant(code: &[Instruction]) -> bool {
    code.iter()
        .any(|instruction| matches!(instruction, Instruction::FetchNamedClassConstant { .. }))
}

#[test]
fn a_method_call_with_a_built_in_constant_gets_a_site() {
    let code = body("<?php function f($s) { return $s->fetch(PDO::FETCH_NUM); }");
    assert!(!reads_constant(&code));
    assert!(
        code.iter()
            .any(|instruction| matches!(instruction, Instruction::CallMethod { .. }))
    );
}

#[test]
fn imports_and_namespaces_decide_which_class_it_is() {
    for literal in [
        "<?php namespace App; use PDO; function f() { return pdo::FETCH_NUM; }",
        "<?php namespace App; use PDO as Db; function f() { return Db::FETCH_NUM; }",
        "<?php namespace App; function f() { return \\PDO::FETCH_NUM; }",
    ] {
        assert!(!reads_constant(&body(literal)), "{literal}");
    }
    for read in [
        "<?php namespace App; function f() { return PDO::FETCH_NUM; }",
        "<?php use App\\PDO; function f() { return PDO::FETCH_NUM; }",
        "<?php function f() { return PDO::fetch_num; }",
        "<?php function f() { return PDO::OTHER; }",
    ] {
        assert!(reads_constant(&body(read)), "{read}");
    }
}
