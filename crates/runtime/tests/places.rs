//! Places that a path names and the interpreter changes where they are
//! (`calls::fast_places` and `calls::fast_references` in `phera-vm`),
//! checked against PHP 8.5: elements written, removed and passed by
//! reference below properties, typed properties, static properties and
//! references; what copies, clones and dumps show of them afterwards; the
//! errors, hooks and magic methods that answer instead; destructors;
//! declared properties of built-in objects; variables that hold a
//! reference; and `foreach` by reference.
//!
//! `places/tNN-*.php.out` is what `php -n` prints. When a PHP 8.5 binary is
//! found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the test checks
//! that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/places")
}

fn normalize(output: &[u8]) -> String {
    String::from_utf8_lossy(output).replace(&fixtures().display().to_string(), "%DIR%")
}

fn check(name: &str) {
    let script = fixtures().join(format!("{name}.php"));
    let expected = std::fs::read_to_string(fixtures().join(format!("{name}.php.out")))
        .expect("expected output");
    if let Some(php) = find_php()
        && php_version_id().is_some_and(|id| (80500..80600).contains(&id))
    {
        let output = Command::new(php)
            .arg("-n")
            .arg(&script)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run PHP");
        assert_eq!(
            normalize(&output.stdout),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    assert_eq!(
        normalize(&result.output),
        expected,
        "{name}: Phera differs from PHP"
    );
}

#[test]
fn values_and_copies() {
    check("t01-values");
}

#[test]
fn references() {
    check("t02-references");
}

#[test]
fn refusals() {
    check("t03-refusals");
}

#[test]
fn destructors() {
    check("t04-destructors");
}

#[test]
fn built_in_properties() {
    check("t05-built-in-properties");
}

#[test]
fn variables() {
    check("t06-variables");
}

#[test]
fn foreach_by_reference() {
    check("t07-foreach-by-reference");
}
