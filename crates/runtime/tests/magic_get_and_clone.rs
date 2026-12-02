//! `__get` and `clone` that the interpreter loop enters itself
//! (`calls::fast_magic` in the VM), checked against PHP 8.5.
//!
//! `magic_get_and_clone/get.php` reads properties that call `__get`:
//! undeclared and out-of-scope names, the recursion guard (same name, other
//! name, per object, popped by an exception), `debug_backtrace()` and
//! exception traces inside `__get`, a dynamic property taking precedence,
//! typed and by-reference `__get`, chained paths, lazy objects and fibers.
//! `magic_get_and_clone/clone.php` clones plain objects, objects with a
//! `__clone`, date objects and their subclasses, and every object the VM
//! clones itself (private `__clone`, a throwing one, references, `clone`
//! with properties, readonly properties, lazy objects, enums, closures,
//! generators, destructors).
//! `magic_get_and_clone/chains.php` reads chains with `__get` in the middle
//! (`$m->author->name`), which the compiler splits into one read per
//! property: warnings on null and scalars, `isset`, `empty`, `??`, `?->`,
//! exceptions, the recursion guard, writes, `unset` and references through
//! a chain, and when the intermediate object is destroyed.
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
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/magic_get_and_clone")
}

fn normalize_dir(output: &str, directory: &Path) -> String {
    let raw = directory.to_string_lossy();
    let escaped = raw.replace('/', "\\/");
    output
        .replace(&escaped, "<DIR>")
        .replace(raw.as_ref(), "<DIR>")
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
            normalize_dir(&String::from_utf8_lossy(&output.stdout), &directory),
            expected,
            "{name}.php.out is not what PHP prints"
        );
    }
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    assert_eq!(result.status, 0, "{name}.php exited with {}", result.status);
    assert_eq!(
        normalize_dir(&String::from_utf8_lossy(&result.output), &directory),
        expected,
        "{name}: Phera differs from PHP"
    );
}

#[test]
fn magic_get() {
    check("get");
}

#[test]
fn clone() {
    check("clone");
}

#[test]
fn magic_get_in_chains() {
    check("chains");
}
