//! CLI integration tests for `phera build --native --emit-rust-only`.

use std::fs;
use std::process::Command;

use phera_aot::blake2b_128;

fn phera_bin() -> &'static str {
    env!("CARGO_BIN_EXE_phera")
}

#[test]
fn build_native_emit_rust_only_single_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("app.php");
    let php = r#"<?php
class Acc {
    public int $total = 0;
    public function add(int $n): int {
        $this->total += $n;
        return $this->total;
    }
}
$a = new Acc();
for ($i = 1; $i <= 10; $i++) {
    $a->add($i);
}
echo $a->total, "\n";
"#;
    fs::write(&script, php).expect("write script");

    let out_dir = dir.path().join("native-crate");
    let output = Command::new(phera_bin())
        .args([
            "build",
            "--native",
            "--emit-rust-only",
            "--native-out",
            out_dir.to_str().unwrap(),
            script.to_str().unwrap(),
        ])
        .output()
        .expect("run phera build --native --emit-rust-only");
    assert!(
        output.status.success(),
        "phera build failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let cargo_toml = fs::read_to_string(out_dir.join("Cargo.toml")).expect("Cargo.toml");
    let main_rs = fs::read_to_string(out_dir.join("src/main.rs")).expect("src/main.rs");
    let mod_rs = fs::read_to_string(out_dir.join("src/generated/mod.rs")).expect("mod.rs");
    let u0_rs = fs::read_to_string(out_dir.join("src/generated/u0.rs")).expect("u0.rs");

    assert!(cargo_toml.contains("unsafe_code = \"forbid\""));
    assert!(main_rs.contains("#![forbid(unsafe_code)]"));
    assert!(main_rs.contains("phera_cli::main_with_native(Some(generated::registry()))"));
    assert!(mod_rs.contains("pub fn registry() -> Arc<NativeAotRegistry>"));
    assert!(u0_rs.contains("pub fn phera_aot_u0_f0"));
    assert!(u0_rs.contains("pub fn phera_aot_u0_f1"));
    assert!(!u0_rs.contains("unsafe"));
}

#[test]
fn build_native_emit_rust_only_project_with_hot_filter() {
    let dir = tempfile::tempdir().expect("tempdir");
    let helper = dir.path().join("helper.php");
    let entry = dir.path().join("index.php");

    let helper_src = r#"<?php
function hot_fn(int $x): int { return $x * 2 + 1; }
function cold_fn(int $x): int { return $x - 1; }
"#;
    let entry_src = r#"<?php
require __DIR__ . '/helper.php';
echo hot_fn(20), ":", cold_fn(20), "\n";
"#;
    fs::write(&helper, helper_src).expect("write helper");
    fs::write(&entry, entry_src).expect("write entry");

    let helper_hash = blake2b_128(helper_src.as_bytes());
    let helper_hex: String = helper_hash.iter().map(|b| format!("{b:02x}")).collect();
    let hot_json = dir.path().join("hot.json");
    fs::write(
        &hot_json,
        format!(r#"[{{"source_hash": "{helper_hex}", "ordinal": 1}}]"#),
    )
    .expect("write hot.json");

    let out_dir = dir.path().join("native-hot");
    let output = Command::new(phera_bin())
        .args([
            "build",
            "--native",
            "--emit-rust-only",
            "--native-out",
            out_dir.to_str().unwrap(),
            "--hot",
            hot_json.to_str().unwrap(),
            "--entry",
            "index.php",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("run phera build --native --hot");
    assert!(
        output.status.success(),
        "phera build --hot failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let mod_rs = fs::read_to_string(out_dir.join("src/generated/mod.rs")).expect("mod.rs");
    let u0_rs = fs::read_to_string(out_dir.join("src/generated/u0.rs")).expect("u0.rs");
    assert!(mod_rs.contains("phera_aot_u0_f1"));
    assert!(!mod_rs.contains("phera_aot_u0_f0"));
    assert!(!mod_rs.contains("phera_aot_u0_f2"));
    assert!(u0_rs.contains("// PHP: hot_fn"));
    assert!(!u0_rs.contains("// PHP: cold_fn"));
}
