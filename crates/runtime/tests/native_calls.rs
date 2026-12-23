//! Native code called from the interpreter's own loops, checked against
//! PHP 8.5: properties read and written through Reflection, native methods
//! called at a site that knows them (`calls::native_sites` in `phera-vm`)
//! and the engine's functions that run where they are called
//! (`synchronous_intrinsics`): results, warnings, traces and destructors.
//!
//! `native_calls/tNN-*.php.out` is what `php -n` prints. When a PHP 8.5
//! binary is found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the
//! test checks that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/native_calls")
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
fn reflected_properties() {
    check("t01-property-slots");
}

#[test]
fn method_sites() {
    check("t02-native-method-sites");
}

#[test]
fn functions_at_once() {
    check("t03-functions-at-once");
}

#[test]
fn questions() {
    check("t04-questions");
}

#[test]
fn callback_loops() {
    check("t05-callback-loops");
}

#[test]
fn defined_and_compacted() {
    check("t06-defined-and-compacted");
}

#[test]
fn order_around_built_ins() {
    check("t07-order-around-built-ins");
}
