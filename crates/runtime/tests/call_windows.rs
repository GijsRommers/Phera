//! Calls whose arguments go straight into the callee's registers, calls
//! abandoned while an argument is evaluated, and `foreach` loops left by
//! `return`, `break`, an exception, `exit`, a suspended generator or fiber:
//! values, warnings, errors and the order of destructors, against PHP 8.5.
//!
//! `call_windows/*.php.out` is what `php -n` prints. When a PHP 8.5 binary
//! is found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the test checks
//! that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/call_windows")
}

fn normalize(output: &[u8]) -> String {
    String::from_utf8_lossy(output).replace(&fixtures().display().to_string(), "%DIR%")
}

fn run_phera(script: &Path) -> String {
    let result = Runtime::new()
        .run_file_blocking(script, &[], None)
        .expect("run");
    normalize(&result.output)
}

fn run_php(php: &Path, script: &Path) -> String {
    let output = Command::new(php)
        .arg("-n")
        .arg(script)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run PHP");
    normalize(&output.stdout)
}

fn check(name: &str) {
    let script = fixtures().join(format!("{name}.php"));
    let expected = std::fs::read_to_string(fixtures().join(format!("{name}.php.out")))
        .expect("expected output");
    if let Some(php) = find_php()
        && php_version_id().is_some_and(|id| (80500..80600).contains(&id))
    {
        assert_eq!(
            run_php(&php, &script),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    assert_eq!(
        run_phera(&script),
        expected,
        "{name}: Phera differs from PHP"
    );
}

#[test]
fn arguments_are_the_values_php_passes() {
    check("arguments");
}

#[test]
fn abandoned_calls_and_loops_release_in_order() {
    check("loops");
}

#[test]
fn calls_leave_destructors_where_they_were() {
    check("destructors");
}

#[test]
fn objects_pass_the_types_php_lets_them_pass() {
    check("objects");
}

#[test]
fn callables_pass_the_type_php_lets_them_pass() {
    check("callables");
}

#[test]
fn built_ins_take_the_objects_php_lets_them_take() {
    check("builtin_objects");
}

#[test]
fn native_methods_borrow_only_plain_positional_locals() {
    check("native_locals");
}
