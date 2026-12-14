//! Paths the interpreter loop takes itself for Laravel's hot helpers,
//! checked against PHP 8.5.
//!
//! `property_dimensions_and_isset/weak_map_property.php` reads, writes,
//! tests and unsets elements of a `WeakMap` held in a property, as
//! `Illuminate\Support\Once` does (`$this->values[$object][$hash]`): every
//! quiet mode, nested and appending writes, copy-on-write, references,
//! the errors of a missing or non-object key, and readonly, asymmetric,
//! untyped, dynamic and private properties.
//! `property_dimensions_and_isset/isset.php` runs `isset()`, `empty()` and
//! `??` on properties that call `__isset` and `__get`: results of every
//! type, recursion guards (`empty()` keeps the `__isset` guard while its
//! `__get` runs), exceptions, dynamic properties, chained paths and sites
//! that see several classes.
//! `property_dimensions_and_isset/sprintf.php` covers literal formats that
//! compile into concatenation and every specifier of the native formatter,
//! with its errors.
//!
//! Each case runs at counts 1, 3 and 300, so that it is seen cold and hot.
//! `*.php.out` is what `php -n` (PHP 8.5) prints; when a PHP 8.5 binary is
//! found (`PHERA_PHP`, Homebrew's or `php` on the `PATH`), the test checks
//! that file against it as well.

use std::path::{Path, PathBuf};
use std::process::Command;

use phera_extension_api::testing::oracle::{find_php, php_version_id};
use phera_runtime::Runtime;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/property_dimensions_and_isset")
}

fn check(name: &str) {
    let directory = fixtures();
    let script = directory.join(format!("{name}.php"));
    let expected = std::fs::read_to_string(directory.join(format!("{name}.php.out")))
        .expect("expected output");
    if let Some(php) = find_php()
        && php_version_id().is_some_and(|id| id / 100 == 805)
    {
        let output = Command::new(php)
            .arg("-n")
            .arg(&script)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .output()
            .expect("run PHP");
        assert!(output.status.success(), "PHP failed on {name}.php");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    assert_eq!(result.status, 0, "{name}.php exited with {}", result.status);
    assert_eq!(
        String::from_utf8_lossy(&result.output),
        expected,
        "{name}: Phera differs from PHP"
    );
}

#[test]
fn weak_map_property() {
    check("weak_map_property");
}

#[test]
fn magic_isset() {
    check("isset");
}

#[test]
fn sprintf() {
    check("sprintf");
}

#[test]
fn native_calls() {
    check("native_calls");
}
