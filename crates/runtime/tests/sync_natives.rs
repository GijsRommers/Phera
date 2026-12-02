//! Native calls that run synchronously from the interpreter loop although
//! they once left it for the general native call, checked against PHP
//! 8.5: a variable sent to a by-reference parameter (`preg_match`'s
//! `$matches`, `preg_replace`'s `$count`), the synchronous body an
//! asynchronous function selects for arguments without objects
//! (`implode`, `in_array`, `array_search`, `array_unique`,
//! `preg_replace`), and literal patterns that PCRE finds by address.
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
