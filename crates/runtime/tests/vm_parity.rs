//! Compare the interpreter with recorded output and live PHP 8.5.
//! Each program in `vm_parity/` has a matching `.php.out` recorded with `php -n`.
//! The CLI PHPT suite independently runs all the fixtures under `tests/fixtures/`.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

/// The benchmarks whose output is the same wherever it runs.
const BENCHMARKS: [&str; 17] = [
    "bench-arithmetic",
    "bench-array",
    "bench-calls",
    "bench-closures",
    "bench-exceptions",
    "bench-fib",
    "bench-framework-patterns",
    "bench-function-array",
    "bench-function-loop",
    "bench-function-objects",
    "bench-hierarchy",
    "bench-methods",
    "bench-object-sort",
    "bench-objects",
    "bench-properties",
    "bench-typed-objects",
    "bench-value-allocations",
];

fn programs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vm_parity")
}

fn repository() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().expect("the repository")
}

/// Runs a script on the VM every Phera program runs on.
fn run_vm(script: &Path) -> Vec<u8> {
    let result = Runtime::new().run_file_blocking(script, &[], None);
    result.expect("run").output
}

/// What PHP 8.5 prints, if one is installed.
fn run_php(script: &Path) -> Option<Vec<u8>> {
    let php = find_php()?;
    if !php_version_id().is_some_and(|id| (80500..80600).contains(&id)) {
        return None;
    }
    let run = Command::new(php)
        .args(["-n", "-d", "display_errors=1", "-d", "log_errors=0"])
        .arg(script)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run PHP");
    Some(run.stdout)
}

/// The output as text, with the directory of the programs replaced.
fn readable(output: &[u8]) -> String {
    String::from_utf8_lossy(output).replace(&programs().display().to_string(), "%DIR%")
}

/// Holds a program of this test to PHP's recorded output on the VM.
fn check(name: &str) {
    let script = programs().join(format!("{name}.php"));
    let expected = std::fs::read_to_string(programs().join(format!("{name}.php.out")))
        .expect("the recorded output");
    if let Some(php) = run_php(&script) {
        assert_eq!(
            readable(&php),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let vm = run_vm(&script);
    assert_eq!(readable(&vm), expected, "{name}: the VM differs from PHP");
}

#[test]
fn integers_overflow_and_floats_follow_ieee_754() {
    check("numbers");
}

#[test]
fn a_condition_on_nan_warns() {
    check("nan-conditions");
}

#[test]
fn a_return_type_is_checked_inside_the_try() {
    check("return-checks");
}

#[test]
fn an_arrow_function_that_never_returns_runs_its_body_as_a_statement() {
    check("never-arrows");
}

#[test]
fn the_type_of_a_constant_names_the_class_that_declares_it() {
    check("constant-types");
}

#[test]
fn arrays_and_strings_are_copied_and_references_shared() {
    check("copies-and-references");
}

#[test]
fn frame_ownership_tracks_arguments_and_captures() {
    check("frame-ownership");
}

#[test]
fn finally_destructors_and_handlers_run_in_order() {
    check("exceptions-and-destructors");
}

#[test]
fn classes_and_magic_methods() {
    check("objects");
}

#[test]
fn a_static_property_counts_in_place() {
    check("static-counters");
}

#[test]
fn strict_types_convert_nothing() {
    check("strict-types");
}

#[test]
fn names_returns_and_the_end_of_a_script() {
    check("names-and-endings");
}

#[test]
fn kernels_of_the_zend_benchmark() {
    check("zend-kernels");
}

#[test]
fn the_built_ins_with_a_kernel() {
    check("kernels");
}

/// The benchmarks print results, not times, so their output is comparable.
#[test]
fn benchmarks_give_the_same_results_as_php() {
    for name in BENCHMARKS {
        let script = repository().join(format!("benchmarks/{name}.php"));
        let vm = run_vm(&script);
        if let Some(php) = run_php(&script) {
            assert_eq!(readable(&vm), readable(&php), "{name}: differs from PHP");
        }
    }
}
