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
                .any(|line| line.starts_with("jit exit spin ") && !line.ends_with("work=0")),
            enabled == "1",
            "{log}"
        );
        assert!(log.lines().all(|l| l.starts_with("jit ")), "{log}");
    }
}

#[test]
fn explicit_returns_allow_straight_line_regions_and_direct_leaves() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("returns.php");
    std::fs::write(
        &file,
        r#"<?php
function leaf(int $x): int { return $x * 2; }
function relay(int $x): int { return leaf($x); }
function arithmetic(int $x) {
    return (((((($x + 1) * 2 + 3) * 4 + 5) * 6 + 7) * 8 + 9) * 10);
}
function caller(int $x) {
    return ((((((relay($x) + 1) * 2 + 3) * 4 + 5) * 6 + 7) * 8 + 9) * 10);
}
for ($i = 1; $i <= 64; ++$i) echo arithmetic($i), " ", caller($i), "\n";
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
        for (name, work) in [("arithmetic", 0), ("caller", 2)] {
            assert_eq!(
                log.lines()
                    .any(|line| line.starts_with(&format!("jit exit {name} @0 -> "))
                        && line.ends_with(&format!("work={work}"))
                        && !line.contains("-> 0 ")),
                enabled == "1",
                "{log}"
            );
        }
    }
}
