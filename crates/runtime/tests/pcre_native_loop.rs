//! `preg_replace_callback` and `preg_replace_callback_array`, whose
//! callbacks run on the VM's frame stack (the PCRE extension's
//! `CallbackLoop`, `calls::native_extension_loops` in the VM), checked
//! against PHP 8.5: every kind of callable and returned value, the flags,
//! `$count` and `preg_last_error()`, exceptions from a callback or a
//! `__toString()` with one subject and with an array of them, nested and
//! recursive calls, and the traces a PHP error handler sees. Each fixture
//! mixes calls the frame stack takes with calls that keep the async path
//! (a `'Class::method'` string, a by-reference parameter, named
//! arguments), and most run twice, cold and hot.
//!
//! `pcre_native_loop/tNN-*.php.out` is what `php -n` prints, with the
//! fixture directory as `%DIR%`. When a PHP 8.5 binary is found
//! (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the test checks that
//! file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pcre_native_loop")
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
fn callables_and_returned_values() {
    check("t01-callables");
}

#[test]
fn matches_flags_and_counts() {
    check("t02-matches");
}

#[test]
fn exceptions() {
    check("t03-exceptions");
}

#[test]
fn error_handlers() {
    check("t04-handlers");
}

#[test]
fn carbon_iso_format() {
    check("t05-carbon");
}
