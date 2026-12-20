//! CLI integration tests for `phera build --emit-rust-only`.

use std::fs;
use std::process::Command;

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
            "--emit-rust-only",
            // Neither function has a direct form: keep both bodies.
            "--native-bodies",
            "all",
            "--native-out",
            out_dir.to_str().unwrap(),
            script.to_str().unwrap(),
        ])
        .output()
        .expect("run phera build --emit-rust-only");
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
    assert!(main_rs.contains("phera_cli::main_with_embedded_image("));
    assert!(main_rs.contains("include_bytes!(\"app.phb\")"));
    assert!(main_rs.contains("phera_cli::ImageTarget::Cli"));
    let image =
        phera_aot::AotImage::open(&out_dir.join("src/app.phb"), None).expect("embedded image");
    assert!(image.manifest().has_cli);
    assert!(!image.manifest().has_web);
    assert!(image.find_relative("app.php").is_some());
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
for ($i = 0; $i < 4; $i++) {
    echo hot_fn(20), ":";
}
echo cold_fn(20), "\n";
"#;
    fs::write(&helper, helper_src).expect("write helper");
    fs::write(&entry, entry_src).expect("write entry");

    let image = dir.path().join("app.phb");
    let output = Command::new(phera_bin())
        .current_dir(dir.path())
        .args([
            "build",
            "--bytecode",
            "--target",
            "cli",
            "--entry",
            "index.php",
            "-o",
            "app.phb",
        ])
        .output()
        .expect("build bytecode image");
    assert!(output.status.success(), "{output:?}");
    assert!(image.is_file());

    let hot_json = dir.path().join("hot.json");
    let output = Command::new(phera_bin())
        .current_dir(dir.path())
        .args([
            "run",
            "--image",
            "app.phb",
            "--record-hot",
            "hot.json",
            "--hot-coverage",
            "50",
        ])
        .output()
        .expect("record hot functions from bytecode image");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"41:41:41:41:19\n");

    let out_dir = dir.path().join("native-hot");
    let output = Command::new(phera_bin())
        .args([
            "build",
            "--emit-rust-only",
            "--native-out",
            out_dir.to_str().unwrap(),
            "--hot",
            hot_json.to_str().unwrap(),
            // Else the hot function gets a whole-program body instead.
            "--aot2-budget",
            "0",
            "--target",
            "cli",
            "--entry",
            "index.php",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .expect("run phera build --hot");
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

#[test]
fn build_rejects_removed_flag_and_bytecode_conflicts() {
    for flags in [
        &["--native"][..],
        &["--bytecode", "--emit-rust-only"],
        &["--bytecode", "--native-out", "crate"],
        &["--bytecode", "--lto", "fat"],
        &["--native-lto", "off", "--bytecode"],
        &["--bytecode", "--hot", "hot.json"],
        &["--bytecode", "--emit-guarded"],
        &["--emit-rust-only", "-o", "app"],
    ] {
        let output = Command::new(phera_bin())
            .arg("build")
            .args(flags)
            .output()
            .expect("run build");
        assert_eq!(output.status.code(), Some(2), "{flags:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let expected = if flags == ["--native"] {
            "Unknown build option: --native"
        } else if flags.contains(&"--bytecode") {
            "cannot be used with --bytecode"
        } else {
            "--output cannot be used with --emit-rust-only"
        };
        assert!(stderr.contains(expected), "{flags:?}: {stderr}");
    }
}

#[cfg(unix)]
#[test]
fn default_build_installs_executable_at_default_or_explicit_output() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("index.php"), "<?php echo 42;").expect("write script");

    // Exercise the default link and install path without a nested optimized build.
    let cargo = dir.path().join("test-cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
set -eu
[ "$1" = build ]
[ "$2" = --release ]
[ "$3" = --manifest-path ]
[ -s "$(dirname "$4")/src/app.phb" ]
[ "$5" = --target-dir ]
mkdir -p "$6/release"
printf '#!/bin/sh\necho linked\n' > "$6/release/phera-app"
chmod 755 "$6/release/phera-app"
"#,
    )
    .expect("write test cargo");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755))
        .expect("make test cargo executable");

    for (flags, relative_path) in [
        (&[][..], "var/phera/app"),
        (&["--output", "dist/my-app"][..], "dist/my-app"),
    ] {
        let path = dir.path().join(relative_path);
        let output = Command::new(phera_bin())
            .current_dir(dir.path())
            .env("CARGO", &cargo)
            .env_remove("CARGO_TARGET_DIR")
            .arg("build")
            .args(flags)
            .output()
            .expect("build native");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            path.canonicalize().unwrap().to_str().unwrap()
        );
        let application = Command::new(path)
            .output()
            .expect("run installed executable");
        assert!(application.status.success());
        assert_eq!(application.stdout, b"linked\n");
    }
    assert!(!dir.path().join("var/phera/app.phb").exists());
}

/// Whole-program bodies are for functions that gain from them: a loop does, a
/// getter that only other code calls does not, and recursion on integers has
/// a faster interpreter. A profile that saw the getter run gives it a body too.
#[test]
fn whole_program_bodies_go_to_the_functions_that_gain() {
    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("app.php");
    let php = r#"<?php
function total(array $rows): int {
    $total = 0;
    foreach ($rows as $row) {
        if ($row['kind'] === 'a' && isset($row['n'])) { $total += strlen($row['kind']) + $row['n']; }
    }
    return $total;
}
function getter(object $o) { return $o->x; }
function fib($n) { if ($n < 2) { return $n; } return fib($n - 1) + fib($n - 2); }
echo total([['kind' => 'a', 'n' => 2]]), getter((object) ['x' => 1]), fib(5);
"#;
    fs::write(&script, php).expect("write script");
    let bodies = |flags: &[&str]| -> Vec<&str> {
        let out = dir.path().join("crate");
        let output = Command::new(phera_bin())
            .args(["build", "--emit-rust-only", "--native-out"])
            .arg(&out)
            .args(flags)
            .arg(&script)
            .output()
            .expect("run phera build");
        assert!(output.status.success(), "{output:?}");
        let Ok(source) = fs::read_to_string(out.join("src/generated/aot2.rs")) else {
            return Vec::new();
        };
        let names = ["total", "getter", "fib"].into_iter();
        names
            .filter(|name| source.contains(&format!(", \"{name}\", aot2_")))
            .collect()
    };
    assert_eq!(bodies(&[]), ["total"]);
    assert_eq!(bodies(&["--aot2-all"]), ["total", "getter", "fib"]);
    assert!(bodies(&["--aot2-budget", "0"]).is_empty());

    let hot = dir.path().join("hot.json");
    let recorded = Command::new(phera_bin())
        .args(["run", "--hot-coverage", "100", "--record-hot"])
        .args([&hot, &script])
        .output()
        .expect("record a profile");
    assert!(recorded.status.success(), "{recorded:?}");
    let hot = hot.to_str().expect("a path in UTF-8");
    assert_eq!(bodies(&["--hot", hot]), ["total", "getter"]);
}
