//! The hosted path must actually execute compact instructions around calls
//! into the request VM, including a return to the requiring file.
#![cfg(feature = "word-vm")]

use std::fs;
use std::process::Command;

#[test]
fn an_include_can_return_to_compact_dispatch_without_replaying_php() {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("entry.php");
    fs::write(
        &script,
        r#"<?php
$visits = 0;
$value = require __DIR__ . '/load.php';
require_once __DIR__ . '/load.php';
echo $visits, " ", $value + 1, "\n";
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("load.php"),
        r#"<?php
++$visits;
try {
    return 40 + $visits;
} finally {
    echo "loaded\n";
}
"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_phera"))
        .env_remove("PHERA_INSTRUCTION_COUNT")
        .env("PHERA_WORD_VM_STATS", "1")
        .arg(&script)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(output.stdout, b"loaded\n1 42\n");
    if !cfg!(feature = "word-vm-stats") {
        assert!(stderr.is_empty(), "{stderr}");
        return;
    }
    let (windowed, completed) = stderr
        .trim()
        .strip_prefix("word-vm windowed=")
        .and_then(|line| line.split_once(" completed="))
        .unwrap_or_else(|| panic!("missing dispatch counts in {stderr:?}"));
    let completed = completed.parse::<u64>().unwrap();
    assert!(completed > 0 && completed < windowed.parse::<u64>().unwrap());
}
