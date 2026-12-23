//! Edge cases from the review of PR #256 (Tier 2 runs object code), checked
//! against PHP 8.5: `$this` lifetime, object ids, typed properties,
//! `strict_types`, magic and visibility, calls, constructors, arrays and
//! control flow, borrowed `$this` and recycled object shells.
//!
//! Each `review_256/tNN-*.php` runs every case at loop counts 1, 3, 300 and
//! 5000 (`driver.php`), so that the same code runs cold in Tier 1 and hot in
//! Tier 2, and prints one line per count (the full output for the small
//! counts, an md5 for the large ones). `tNN-*.php.out` is what `php -n`
//! prints. When a PHP binary is found (`PHERA_PHP`, Homebrew's or `php` on
//! the `PATH`), the test checks that file against it as well.
//!
//! One case is known to differ from PHP, and its Phera output is pinned in
//! `tNN-*.phera.out` with the reason below ([`KNOWN_DIFFERENCES`]); the test
//! fails if the pinned file differs from PHP's anywhere else.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::find_php;
use phera_runtime::Runtime;

/// Cases whose Phera output differs from PHP's on purpose, with the reason.
const KNOWN_DIFFERENCES: &[(&str, &str, &str)] = &[(
    "t02-object-ids",
    "cycles",
    "gc_collect_cycles() calls the destructors of garbage objects in the order they \
     were made; PHP calls them in the order of its root buffer, which depends on \
     when each value was last released and on how PHP compacts that buffer. \
     Phera keeps no root buffer (docs/decisions/2026-11-19-the-cycle-collector-\
     counts-allocations-and-uses-trial-deletion.md).",
)];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/review_256")
}

/// Normalizes the fixture directory in `output` to `%DIR%`, as `driver.php`
/// does for what the cases print.
fn normalize(output: &[u8], directory: &Path) -> String {
    String::from_utf8_lossy(output).replace(&directory.display().to_string(), "%DIR%")
}

fn run_phera(script: &Path) -> String {
    let result = Runtime::new()
        .run_file_blocking(script, &[], None)
        .expect("run");
    assert_eq!(
        result.status,
        0,
        "{} exited with {}",
        script.display(),
        result.status
    );
    normalize(&result.output, &fixtures())
}

fn run_php(php: &Path, script: &Path) -> String {
    let output = Command::new(php)
        .arg("-n")
        .arg(script)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("run PHP");
    assert!(
        output.status.success(),
        "PHP failed on {}",
        script.display()
    );
    normalize(&output.stdout, &fixtures())
}

/// The output lines of case `case` (from its first line to the next case's).
fn case_lines(output: &str, case: &str) -> Vec<usize> {
    let header = format!("{case} n=");
    let mut inside = false;
    let mut lines = Vec::new();
    for (number, line) in output.lines().enumerate() {
        let starts_a_case = line.contains(" n=") && line.contains(" r=");
        if starts_a_case {
            inside = line.starts_with(&header);
        }
        if inside {
            lines.push(number);
        }
    }
    lines
}

fn check(name: &str) {
    let directory = fixtures();
    let script = directory.join(format!("{name}.php"));
    let expected = std::fs::read_to_string(directory.join(format!("{name}.php.out")))
        .expect("expected output");
    if let Some(php) = find_php() {
        assert_eq!(
            run_php(&php, &script),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let actual = run_phera(&script);
    let known: Vec<_> = KNOWN_DIFFERENCES
        .iter()
        .filter(|(file, ..)| *file == name)
        .collect();
    if known.is_empty() {
        assert_eq!(actual, expected, "{name}: Phera differs from PHP");
        return;
    }
    // The pinned output may differ from PHP's only in the known cases.
    let pinned = std::fs::read_to_string(directory.join(format!("{name}.phera.out")))
        .expect("pinned Phera output");
    let allowed: Vec<usize> = known
        .iter()
        .flat_map(|(_, case, _)| case_lines(&expected, case))
        .collect();
    let (pinned_lines, expected_lines): (Vec<_>, Vec<_>) =
        (pinned.lines().collect(), expected.lines().collect());
    assert_eq!(
        pinned_lines.len(),
        expected_lines.len(),
        "{name}: line count"
    );
    for (number, (pinned, expected)) in pinned_lines.iter().zip(&expected_lines).enumerate() {
        assert!(
            pinned == expected || allowed.contains(&number),
            "{name}: line {} differs outside the known cases:\n  php:   {expected}\n  phera: {pinned}",
            number + 1
        );
    }
    assert_eq!(actual, pinned, "{name}: Phera's output changed");
}

#[test]
fn this_lifetime() {
    check("t01-this-lifetime");
}

#[test]
fn object_ids() {
    check("t02-object-ids");
}

#[test]
fn typed_properties() {
    check("t03-typed-properties");
}

#[test]
fn strict_types() {
    check("t04-strict");
}

#[test]
fn magic_and_visibility() {
    check("t05-magic-visibility");
}

#[test]
fn calls() {
    check("t06-calls");
}

#[test]
fn constructors() {
    check("t07-construct");
}

#[test]
fn arrays_and_control_flow() {
    check("t08-arrays-flow");
}

#[test]
fn borrowed_this_and_recycled_objects() {
    check("t09-borrowed-and-recycled");
}
