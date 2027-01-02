//! Exercise the real CLI with the same script and compare its output with
//! PHP. Require native execution so an interpreter-only pass cannot go green.
#![cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use std::process::Command;

#[test]
fn jit_on_off_and_php_agree_at_side_exits() {
    let source = include_str!("../../../tests/fixtures/jit/side-exits.phpt");
    let (script, expected) = source
        .split_once("--FILE--\n")
        .unwrap()
        .1
        .split_once("--EXPECT--\n")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("jit.php");
    std::fs::write(&file, script).unwrap();
    if let Some(php) = std::env::var_os("PHERA_PHP") {
        let out = Command::new(php).arg(&file).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, expected.as_bytes());
    }
    for enabled in ["0", "1"] {
        let out = Command::new(env!("CARGO_BIN_EXE_phera"))
            .env("PHERA_JIT", enabled)
            .env("PHERA_JIT_TRACE", "1")
            .arg(&file)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{log}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{log}");
        assert_eq!(
            log.lines()
                .any(|line| line.starts_with("jit exit loop spin ") && !line.ends_with("work=0")),
            enabled == "1",
            "{log}"
        );
        assert!(log.lines().all(|l| l.starts_with("jit ")), "{log}");
    }
}

#[test]
fn only_loops_run_native_and_they_call_direct_leaves() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("returns.php");
    std::fs::write(
        &file,
        r#"<?php
function leaf(int $x): int { return $x * 2; }
function relay(int $x): int { return leaf($x); }
function straight(int $x) {
    return (((((($x + 1) * 2 + 3) * 4 + 5) * 6 + 7) * 8 + 9) * 10);
}
function arithmetic(int $x) {
    for ($i = 0; $i < 30; ++$i) $x = (($x + 1) * 2 + 3) % 1009;
    return $x;
}
function caller(int $x) {
    for ($i = 0; $i < 30; ++$i) $x = ((relay($x) + 1) * 2 + 3) % 1009;
    return $x;
}
for ($i = 1; $i <= 64; ++$i) echo straight($i), " ", arithmetic($i), " ", caller($i), "\n";
try { caller(PHP_INT_MAX); }
catch (TypeError $e) { echo $e->getMessage(), "\n"; }
"#,
    )
    .unwrap();
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP 8.5 required");
    let oracle = Command::new(php).arg("-n").arg(&file).output().unwrap();
    assert!(oracle.status.success(), "{oracle:?}");
    for enabled in ["0", "1"] {
        let out = Command::new(env!("CARGO_BIN_EXE_phera"))
            .env("PHERA_JIT", enabled)
            .env("PHERA_JIT_TRACE", "1")
            .arg(&file)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{log}");
        assert_eq!(out.stdout, oracle.stdout, "{log}");
        for name in ["arithmetic", "caller"] {
            assert_eq!(
                log.lines()
                    .any(|line| line.starts_with(&format!("jit exit {name} @"))
                        && !line.ends_with("work=0")),
                enabled == "1",
                "{name}: {log}"
            );
        }
        // The way into native code and out again costs more than this saves.
        assert!(!log.contains(" straight @"), "{log}");
    }
}

/// Calls count as work, and so do rounds that make none. When that is spent,
/// the loop goes on in native code after the pause, whatever the number of
/// calls in a round.
#[test]
fn loops_with_calls_stay_native_from_slice_to_slice() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("slices.php");
    std::fs::write(
        &file,
        r#"<?php
class Base { public function inherited() { return 1; } }
class Child extends Base {
    public function both() { return self::fixed() + parent::inherited(); }
    public static function fixed() { return 2; }
}
function twice($x) { return $x * 2; }
function methods($object) {
    $sum = 0;
    for ($i = 0; $i < 300000; $i++) { $sum += $object->both() + Child::fixed(); }
    return $sum;
}
function direct() {
    $sum = 0;
    for ($i = 0; $i < 300000; $i++) { $sum += twice($i); }
    return $sum;
}
function rarely() {
    $sum = 0;
    for ($i = 0; $i < 600000; $i++) { if ($i % 1000000 === 0) { $sum += twice(3); } $sum += $i & 3; }
    return $sum;
}
echo methods(new Child), " ", direct(), " ", rarely(), "\n";
"#,
    )
    .unwrap();
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP 8.5 required");
    let oracle = Command::new(php).arg("-n").arg(&file).output().unwrap();
    assert!(oracle.status.success(), "{oracle:?}");
    for enabled in ["0", "1"] {
        let out = Command::new(env!("CARGO_BIN_EXE_phera"))
            .env("PHERA_JIT", enabled)
            .env("PHERA_JIT_TRACE", "1")
            .arg(&file)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{log}");
        assert_eq!(out.stdout, oracle.stdout, "{log}");
        for name in ["methods", "direct", "rarely"] {
            // "jit exit loop methods @10 -> 10 work=65536"
            let exits: Vec<(&str, &str)> = log
                .lines()
                .filter_map(|line| line.strip_prefix(&format!("jit exit loop {name} @")))
                .map(|line| {
                    let (from, rest) = line.split_once(" -> ").unwrap();
                    (from, rest.split_once(' ').unwrap().0)
                })
                .collect();
            if enabled == "0" {
                assert!(exits.is_empty(), "{log}");
                continue;
            }
            let (last, slices) = exits.split_last().expect("a native loop");
            assert!(slices.len() >= 5, "{log}");
            assert!(slices.iter().all(|(from, to)| from == to), "{log}");
            assert_ne!(last.0, last.1, "{log}");
        }
    }
}

/// Everything in the loop is in native code, also what it calls. Where that
/// stops, PHP sees the calls that were finished and nothing of the one that
/// was not.
#[test]
fn loops_with_several_calls_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/loops-with-calls.php"
        ),
        &[
            "basics",
            "floats",
            "aliases",
            "hands",
            "moved",
            "sometimes",
            "restarts",
            "statics",
            "breaks",
            "overflows",
            "typeerror",
            "throws",
            "warns",
            "kinds",
            "objects",
            "ids",
            "maxed",
        ],
    );
}

/// No object is made for a `new` in native code, until the loop stops. PHP sees
/// the same ones as always, with the same numbers.
#[test]
fn loops_that_make_objects_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/loops-with-new.php"
        ),
        &[
            "discarded",
            "escapes",
            "halfway",
            "kinds",
            "locals",
            "many",
            "observed",
            "pairs",
            "plain",
            "static_new",
            "vectors",
        ],
    );
}

/// What a class does when its objects come, go or are looked at: numbers,
/// destructors, hooks, lazy objects, errors in the constructor, weak
/// references and the garbage collector.
#[test]
fn php_sees_the_objects_of_native_loops_as_always() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/new-objects-seen-by-php.php"
        ),
        &[
            "again",
            "holes",
            "inside_empties",
            "inside_hidden",
            "inside_nulled",
            "inside_open",
            "inside_typed",
            "memory",
            "numbers",
            "open",
            "out",
            "refused",
            "returned",
            "troubled",
            "weak",
        ],
    );
}

/// A loop takes over an object of the VM that misses a property. A class that
/// wants to hear about that keeps it in the VM.
#[test]
fn native_loops_take_over_only_plain_objects() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/objects-taken-over.php"
        ),
        &[
            "nothing_Plain",
            "own_write_Plain",
            "own_write_Typed",
            "writes_Nullable",
            "writes_Plain",
            "writes_Typed",
        ],
    );
}

/// A call or `new` on only some of the ways through a loop.
#[test]
fn native_loops_with_calls_after_conditions_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/calls-after-conditions.php"
        ),
        &[
            "changed",
            "either",
            "gone",
            "inside",
            "matched",
            "methods",
            "mixed",
            "onward",
            "overflows",
            "seen",
            "skipped",
            "some",
            "stops",
            "two",
            "until",
            "unused",
            "variables",
        ],
    );
}

/// `$query = $query->where($i)` gives back the object that only `$query` holds.
#[test]
fn native_loops_keep_objects_in_their_variables() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/objects-kept.php"
        ),
        &[
            "chain",
            "fluent",
            "links",
            "moved",
            "replaced",
            "temporary",
            "throws",
            "weak",
        ],
    );
}

/// Native code goes on with a loop of a function that Tier 2 called, with all
/// its callers waiting, and Tier 2 goes on after it.
#[test]
fn loops_of_called_functions_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/called-loops.php"
        ),
        &[
            "Filled::make",
            "counted",
            "defaults",
            "down",
            "early",
            "grows",
            "holds",
            "labels",
            "last",
            "nested",
            "thrown",
            "unknown",
        ],
    );
}

/// Tier 2 leaves a long loop that only calculates to native code, and goes on
/// where that stops.
#[test]
fn loops_over_numbers_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/number-loops.php"
        ),
        &["escapes", "nested", "lengths", "adds"],
    );
}

/// Strings that were there before a loop are passed on, compared and measured.
#[test]
fn native_loops_use_strings() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/strings.php"
        ),
        &[
            "App\\acrossFirst",
            "App\\acrossSecond",
            "App\\both_ways",
            "App\\bound",
            "App\\carried",
            "App\\casts",
            "App\\kept_by",
            "App\\last_one",
            "App\\later",
            "App\\lengths",
            "App\\loose",
            "App\\maybe",
            "App\\modes",
            "App\\same",
            "App\\states",
            "App\\swapped",
            "App\\thrown",
            "App\\tokens",
            "App\\truth",
            "App\\types",
            "App\\ways",
        ],
    );
}

/// An integer becomes a float with and without `strict_types`. Everything else
/// that the two modes do differently is left to the VM.
#[test]
fn loops_that_call_into_a_file_with_other_strictness_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/strict-calls.php"
        ),
        &["strict_loop", "weak_loop", "weak_result"],
    );
}

/// Tier 2 has the end of such a loop without going round, which no native code
/// can beat.
#[test]
fn a_loop_that_only_counts_stays_out_of_native_code() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("counts.php");
    std::fs::write(
        &file,
        r#"<?php
function nothing($a) {}
function passes() { for ($i = 0; $i < 300000; $i++) nothing("text"); return $i; }
function measures() { for ($i = 0; $i < 300000; $i++) strlen("text"); return $i; }
echo passes(), " ", measures(), "\n";
"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_phera"))
        .env("PHERA_JIT", "1")
        .env("PHERA_JIT_TRACE", "1")
        .arg(&file)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.stdout, b"300000 300000\n", "{log}");
    assert!(!log.contains("jit compile loop"), "{log}");
}

fn native_loops_agree_with_php(file: &str, native: &[&str]) {
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP 8.5 required");
    let oracle = Command::new(php).arg("-n").arg(file).output().unwrap();
    assert!(oracle.status.success(), "{oracle:?}");
    for enabled in ["0", "1"] {
        let out = Command::new(env!("CARGO_BIN_EXE_phera"))
            .env("PHERA_JIT", enabled)
            .env("PHERA_JIT_TRACE", "1")
            .arg(file)
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{log}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&oracle.stdout),
            "PHERA_JIT={enabled}"
        );
        for name in native {
            let ran = log.lines().any(|line| {
                line.starts_with(&format!("jit exit loop {name} ")) && !line.ends_with("work=0")
            });
            assert_eq!(ran, enabled == "1", "{name}\n{log}");
        }
    }
}

#[test]
fn native_array_loops_agree_with_php() {
    native_loops_agree_with_php(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/jit/arrays.php"
        ),
        &[
            "array_transfer",
            "array_presence",
            "array_properties",
            "array_string_keys",
            "array_resume",
        ],
    );
}
