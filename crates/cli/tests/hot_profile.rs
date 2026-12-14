use std::fs;
use std::process::Command;

use serde_json::{Value, json};

#[test]
fn run_records_php_entries_for_native_aot() {
    let dir = tempfile::tempdir().unwrap();
    let script_path = dir.path().join("entry.php");
    let source = r#"<?php
function noop() {}
function recur(int $n): int {
    if ($n < 2) { return $n; }
    return recur($n - 1) + recur($n - 2);
}
class Widget {
    public function value(): string { return 'widget'; }
}
noop();
$fn = 'noop';
$fn();
$widget = new Widget();
for ($i = 0; $i < 3; $i++) { echo $widget->value(), "\n"; }
echo recur(5), "\n";
eval('function ephemeral() {} ephemeral();');
"#;
    fs::write(&script_path, source).unwrap();
    let profile = dir.path().join("hot.json");
    let output = Command::new(env!("CARGO_BIN_EXE_phera"))
        .current_dir(dir.path())
        .args(["run", "--record-hot", "hot.json", "entry.php"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP 8.5 required");
    let expected = Command::new(php)
        .arg("-n")
        .arg(&script_path)
        .output()
        .unwrap();
    assert!(expected.status.success());
    assert_eq!(output.stdout, expected.stdout);
    assert_eq!(output.stderr, expected.stderr);

    let unit = script_path.canonicalize().unwrap();
    let hash = base16ct::lower::encode_string(&phera_aot::blake2b_128(source.as_bytes()));
    let entry = |ordinal, calls, dynamic_ops, name| json!({"source_hash": hash, "ordinal": ordinal, "calls": calls, "dynamic_ops": dynamic_ops, "name": name, "unit": unit});
    let full: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
    assert_eq!(
        full,
        json!({
            "total_calls": 21,
            "functions": [
                entry(2, 15, 65, "recur"),
                entry(3, 3, 0, "Widget::value"),
                entry(1, 2, 1, "noop"),
                entry(0, 1, 51, "{main}")
            ]
        })
    );

    let output = Command::new(env!("CARGO_BIN_EXE_phera"))
        .current_dir(dir.path())
        .args([
            "run",
            "--hot-coverage",
            "50",
            "--record-hot",
            "hot.json",
            "entry.php",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let trimmed: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
    assert_eq!(
        trimmed,
        json!({"total_calls": 21, "functions": [entry(2, 15, 65, "recur")]})
    );
}

#[test]
fn run_counts_callback_reentries_but_not_generator_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let source = r#"<?php
function item(int $n): int { return $n + 1; }
function items(): Generator { yield 1; yield 2; yield 3; }
foreach (items() as $n) { echo $n; }
echo implode(',', array_map('item', [1, 2, 3]));
"#;
    fs::write(dir.path().join("entry.php"), source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_phera"))
        .current_dir(dir.path())
        .args(["run", "--record-hot", "hot.json", "entry.php"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"1232,3,4");

    let result: Value =
        serde_json::from_slice(&fs::read(dir.path().join("hot.json")).unwrap()).unwrap();
    let functions: Vec<_> = result["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["name"].as_str().unwrap(), f["calls"].as_u64().unwrap()))
        .collect();
    assert_eq!(functions, [("item", 3), ("{main}", 1), ("items", 1)]);
}
