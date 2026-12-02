//! Native calls that run synchronously from the interpreter loop although
//! they once left it for the general native call, checked against PHP
//! 8.5: a variable sent to a by-reference parameter (`preg_match`'s
//! `$matches`, `preg_replace`'s `$count`), the synchronous body an
//! asynchronous function selects for arguments without objects
//! (`implode`, `in_array`, `array_search`, `array_unique`,
//! `preg_replace`), literal patterns that PCRE finds by address, direct
//! calls that make a by-reference variable's reference first, arguments the
//! loop sends to intrinsics, variadic built-ins and by-reference
//! parameters, and the built-ins the loop answers itself; `implode()`
//! results of every length (inline and not), and `array_key_exists()` on a
//! property as Eloquent writes it, and by-reference sends from a frame
//! inside `foreach`.
//!
//! `sync_natives/tNN-*.php.out` is what `php -n` prints. When a PHP 8.5
//! binary is found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the
//! test checks that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sync_natives")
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
fn by_reference_arguments() {
    check("t01-preg-by-reference");
}

#[test]
fn literal_patterns_follow_pcre_settings() {
    check("t02-pcre-settings");
}

#[test]
fn selected_synchronous_bodies() {
    check("t03-array-selectors");
}

#[test]
fn direct_calls_with_a_by_reference_variable() {
    check("t04-direct-by-reference");
}

#[test]
fn namespaced_by_reference_calls() {
    check("t05-namespaced-by-reference");
}

#[test]
fn sends_from_the_loop() {
    check("t06-sends");
}

#[test]
fn pure_built_ins_in_the_loop() {
    check("t07-pure-natives");
}

#[test]
fn pure_built_ins_under_strict_types() {
    check("t08-strict-types");
}

#[test]
fn implode_results_of_every_length() {
    check("t09-implode-results");
}

#[test]
fn array_key_exists_on_properties() {
    check("t10-array-key-exists-properties");
}

#[test]
fn by_reference_sends_inside_foreach() {
    check("t11-by-reference-in-foreach");
}
