//! The value of a property assignment whose result nothing reads.

use phera_bytecode::{Function, Instruction};

fn method(body: &str) -> Function {
    let source = format!("<?php class A {{ function f($v, $w = 1) {{ {body} }} }}");
    let unit = phera_compiler::compile(&source, "unread.php").unwrap();
    unit.functions
        .iter()
        .find(|function| &*function.name == "A::f")
        .unwrap()
        .clone()
}

fn kept_results(function: &Function) -> usize {
    function
        .instructions
        .iter()
        .filter(|instruction| matches!(instruction, Instruction::AssignPathFromLocal { .. }))
        .count()
}

#[test]
fn a_statement_writes_without_a_result() {
    let function = method("$this->a = $v; $this->a = $undefined; $this->b[$v][] = $v;");
    assert_eq!(kept_results(&function), 0);
    let direct = |instruction: &&Instruction| matches!(instruction, Instruction::AssignProp { .. });
    assert_eq!(function.instructions.iter().filter(direct).count(), 2);
}

/// With a handler in the function, the path's own temporary is released first.
#[test]
fn another_temporary_may_go_first() {
    let function = method("try { $v = 2; } finally { $w = 3; } $this->a = $v;");
    assert_eq!(kept_results(&function), 0);
}

#[test]
fn a_read_result_is_kept() {
    let function = method("$x = $this->a = $v; return $this->b = $v;");
    assert_eq!(kept_results(&function), 2);
}

/// `__get` runs before the variable is read, so it can change a variable it
/// can reach, or run before the warning about one without a value.
#[test]
fn a_variable_other_code_can_reach_is_read_last() {
    for body in [
        "$r = &$v; $this->a->b = $v;",
        "g(function () use (&$v) {}); $this->a['k'] = $v;",
        "$this->a->b = $undefined;",
        "$$w = 1; $this->a->b = $v;",
    ] {
        assert_eq!(kept_results(&method(body)), 1, "{body}");
    }
}
