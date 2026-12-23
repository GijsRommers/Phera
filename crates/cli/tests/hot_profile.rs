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
    let entry = |ordinal, calls, name| json!({"source_hash": hash, "ordinal": ordinal, "calls": calls, "name": name, "unit": unit});
    // How many instructions ran is the compiler's business.
    let read = || {
        let mut profile: Value = serde_json::from_slice(&fs::read(&profile).unwrap()).unwrap();
        for function in profile["functions"].as_array_mut().unwrap() {
            let steps = function.as_object_mut().unwrap().remove("steps").unwrap();
            assert!(steps.is_u64(), "{steps}");
        }
        profile
    };
    let full = read();
    assert_eq!(
        full,
        json!({
            "total_calls": 21,
            "functions": [
                entry(2, 15, "recur"),
                entry(3, 3, "Widget::value"),
                entry(1, 2, "noop"),
                entry(0, 1, "{main}")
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
    let trimmed = read();
    assert_eq!(
        trimmed,
        json!({"total_calls": 21, "functions": [entry(2, 15, "recur")]})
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
function plus(int $n, int $m): int { return $n + $m; }
echo array_reduce([1, 2], 'plus', 0), count(array_filter([1, 2, 3, 4, 5], 'item'));
echo count(array_map(fn($n) => $n * $n, [1, 2, 3, 4]));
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
    assert_eq!(output.stdout, b"1232,3,4354");

    let result: Value =
        serde_json::from_slice(&fs::read(dir.path().join("hot.json")).unwrap()).unwrap();
    let functions: Vec<_> = result["functions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            // The rest of a closure's name is its file and line.
            let name = f["name"].as_str().unwrap().split(':').next().unwrap();
            (name, f["calls"].as_u64().unwrap())
        })
        .collect();
    assert_eq!(
        functions,
        [
            ("item", 8),
            ("{closure", 4),
            ("plus", 2),
            ("{main}", 1),
            ("items", 1),
        ]
    );
}
