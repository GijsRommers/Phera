//! A warning, an exception, a destructor, a generator that goes on and a
//! backtrace all report where the running frame is, whichever of the loop's
//! steps they come from, and a loop that goes on in Tier 2 does so with the
//! registers of the function it is in. Each `.out` was recorded with PHP 8.5
//! (`php -n steps.php`).

use phera_runtime::Runtime;
use tempfile::tempdir;

fn assert_same_as_php(name: &str, source: &str, expected: &str) {
    let dir = tempdir().expect("directory");
    let script = dir.path().canonicalize().expect("path").join(name);
    std::fs::write(&script, source).expect("write");
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    let output = String::from_utf8(result.output).expect("text");
    for (number, (got, want)) in output.lines().zip(expected.lines()).enumerate() {
        assert_eq!(got, want, "{name}, output line {}", number + 1);
    }
    assert_eq!(output.lines().count(), expected.lines().count(), "{output}");
}

#[test]
fn every_step_reports_its_own_line() {
    assert_same_as_php(
        "steps.php",
        include_str!("step_positions/steps.php"),
        include_str!("step_positions/steps.out"),
    );
}

#[test]
fn a_called_function_loops_with_its_own_registers() {
    assert_same_as_php(
        "called_loops.php",
        include_str!("step_positions/called_loops.php"),
        include_str!("step_positions/called_loops.out"),
    );
}
