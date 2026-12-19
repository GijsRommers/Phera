//! A `require` returns to the requiring file without replaying it, and
//! `require_once` runs an included file only once.

use std::fs;
use std::process::Command;

#[test]
fn an_include_returns_to_the_requiring_file_without_replaying() {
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
        .arg(&script)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(output.stdout, b"loaded\n1 42\n");
}
