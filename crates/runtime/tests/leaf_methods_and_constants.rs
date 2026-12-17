//! Calls the interpreter loop answers without entering the callee, and the
//! lookups behind them, checked against PHP 8.5: methods whose body is one
//! literal `return` or `return $this->prop;` (with return types,
//! visibility, hooks, magic and lazy objects), class constants through
//! `self::`, `static::`, `parent::`, names, objects and strings (late static
//! binding, visibility, enums, errors), and native methods next to the
//! per-request settings of mbstring, PCRE, date and JSON, and scanner
//! messages whose line the lexer works out only when it reports one.
//!
//! `leaf_methods_and_constants/tNN-*.php.out` is what `php -n` prints. When
//! a PHP 8.5 binary is found (`PHERA_PHP`, Homebrew's or `php` on the
//! `PATH`), the test checks that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/leaf_methods_and_constants")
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
fn literal_leaf_methods() {
    check("t01-leaf-literals");
}

#[test]
fn property_leaf_methods() {
    check("t02-leaf-properties");
}

#[test]
fn class_constants() {
    check("t03-class-constants");
}

#[test]
fn native_methods_and_request_settings() {
    check("t04-native-methods");
}

#[test]
fn scanner_messages_keep_their_lines() {
    check("t05-lexer-lines");
}

#[test]
fn forwarding_calls_preserve_scope_types_and_unwind_order() {
    check("t06-call-chains");
}
