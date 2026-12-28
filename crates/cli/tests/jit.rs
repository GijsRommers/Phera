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
