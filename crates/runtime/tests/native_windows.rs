//! Native calls the interpreter finishes without building a future, and
//! native code that calls back into PHP (and into native functions):
//! callbacks that throw, destructors and autoloading inside them, warnings
//! with a handler, property views, generators, and the PCRE settings read
//! on every call. Checked against PHP 8.5.
//!
//! `native_windows/tNN-*.php.out` is what `php -n` prints. When a PHP 8.5
//! binary is found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the
//! test checks that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/native_windows")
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
fn callbacks_and_native_windows() {
    check("t01-callbacks-and-windows");
}
