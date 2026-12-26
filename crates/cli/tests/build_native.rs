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

/// A project, and stand-ins for the tools of a native build that write down
/// how they were called. The "linked" application is this phera, which leaves
/// a raw profile when it is asked for one.
#[cfg(unix)]
struct TrainedProject {
    dir: tempfile::TempDir,
}

#[cfg(unix)]
impl TrainedProject {
    fn new(index: &str) -> Self {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::Builder::new().prefix("with space ").tempdir();
        let dir = dir.expect("tempdir");
        let root = dir.path();
        for name in ["app/public", "bin", "rust/bin", "rust/lib"] {
            fs::create_dir_all(root.join(name)).expect("directory");
        }
        fs::write(root.join("app/public/index.php"), index).expect("index");
        fs::copy(phera_bin(), root.join("bin/phera")).expect("copy phera");
        let tools = [
            (
                "rust/rustc",
                "[ \"$1\" = -vV ] && echo 'rustc 1.0.0' || echo \"$ROOT/rust/lib\"",
            ),
            (
                "rust/bin/llvm-profdata",
                r#"[ "$1" = show ] && { echo 'Total count: 10'; exit; }
echo "profdata $*" >> "$ROOT/log"
while [ "$1" != -o ]; do shift; done
echo merged > "$2""#,
            ),
            (
                "rust/linked",
                r#"[ -z "${LLVM_PROFILE_FILE:-}" ] || echo raw > "${LLVM_PROFILE_FILE%-%p-*}-$$.profraw"
exec "$ROOT/bin/phera" "$@""#,
            ),
            (
                "rust/cargo",
                r#"echo "cargo $*" >> "$ROOT/log"
printf '%s\n' "$CARGO_ENCODED_RUSTFLAGS" | tr '\037' '\n' | sed -n 's/^-Cprofile/flag profile/p' >> "$ROOT/log"
mkdir -p "$6/release"
cp "$ROOT/rust/linked" "$6/release/phera-app""#,
            ),
        ];
        for (name, body) in tools {
            let path = root.join(name);
            fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).expect("tool");
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("executable");
        }
        Self { dir }
    }

    /// Whether the build succeeded, its messages, and the calls of the tools.
    fn build(&self, arguments: &[&str]) -> (bool, String, String) {
        let root = self.dir.path();
        let _ = fs::remove_file(root.join("log"));
        let output = Command::new(root.join("bin/phera"))
            .current_dir(root.join("app"))
            .env("ROOT", root)
            .env("CARGO", root.join("rust/cargo"))
            .env("RUSTC", root.join("rust/rustc"))
            .env(
                "PHERA_WORKSPACE_ROOT",
                concat!(env!("CARGO_MANIFEST_DIR"), "/../.."),
            )
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("LLVM_PROFILE_FILE")
            .args(["build", "--target", "web"])
            .args(arguments)
            .output()
            .expect("run phera build");
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
            fs::read_to_string(root.join("log")).unwrap_or_default(),
        )
    }
}

#[cfg(unix)]
const TRAINED_APP: &str = r#"<?php
function warm(string $name): string { return strrev($name); }
$path = parse_url($_SERVER['REQUEST_URI'], PHP_URL_PATH);
http_response_code(match ($path) { '/missing' => 404, '/broken' => 500, default => 200 });
file_put_contents(__DIR__ . '/../requests', $path . "\n", FILE_APPEND);
echo warm($path);
"#;

#[cfg(unix)]
#[test]
fn training_builds_twice_and_uses_the_recorded_profile() {
    let project = TrainedProject::new(TRAINED_APP);
    let script = project.dir.path().join("app/warm.php");
    fs::write(
        &script,
        "<?php if (file_get_contents(getenv('PHERA_TRAIN_URL') . '/from-script') !== 'tpircs-morf/') exit(3);",
    )
    .expect("script");
    let (built, messages, log) = project.build(&[
        "--train",
        "/ok",
        "--train",
        "404:/missing",
        "--train-script",
        "warm.php",
    ]);
    assert!(built, "{messages}");
    let lines: Vec<_> = log.lines().collect();
    assert_eq!(lines.len(), 5, "{log}");
    assert!(lines[0].starts_with("cargo rustc --release"), "{log}");
    assert!(lines[0].ends_with("-- -Clto=thin"), "{log}");
    assert_eq!(lines[1], "flag profile-generate");
    assert!(lines[2].starts_with("profdata merge -sparse"), "{log}");
    assert_eq!(lines[2].matches("--weighted-input=1,").count(), 2, "{log}");
    for process in ["/server-", "/script-"] {
        assert_eq!(lines[2].matches(process).count(), 1, "{log}");
    }
    // With a profile, thin LTO loses little and needs half the memory.
    assert!(lines[3].starts_with("cargo rustc --release"), "{log}");
    assert!(lines[3].ends_with("-- -Clto=thin"), "{log}");
    assert!(lines[4].starts_with("flag profile-use="), "{log}");
    let profile = std::path::Path::new(&lines[4]["flag profile-use=".len()..]);
    assert_eq!(fs::read_to_string(profile).expect("profile"), "merged\n");

    let requests = fs::read_to_string(project.dir.path().join("app/requests")).expect("requests");
    let count = |path: &str| requests.lines().filter(|line| *line == path).count();
    assert_eq!(
        (count("/ok"), count("/missing"), count("/from-script")),
        (100, 100, 2)
    );
    // The function that ran was chosen for a body.
    let generated = project
        .dir
        .path()
        .join("app/var/phera/native/src/generated");
    let bodies: String = fs::read_dir(generated)
        .expect("generated")
        .map(|file| fs::read_to_string(file.expect("entry").path()).expect("source"))
        .collect();
    assert!(
        bodies.contains("fn phera_aot_") || bodies.contains("warm"),
        "{messages}"
    );

    // Both files repeat the build, without a request.
    let source = |name: &str| {
        let file = project.dir.path().join("app/var/phera/native").join(name);
        fs::read_to_string(file).expect("generated source")
    };
    let sources = || ["src/generated/aot2.rs", "src/generated/mod.rs"].map(source);
    let trained = sources();
    let (built, messages, log) = project.build(&[
        "--hot",
        "var/phera/native/profile/hot.json",
        "--pgo-use",
        &lines[4]["flag profile-use=".len()..],
    ]);
    assert!(built, "{messages}");
    assert_eq!(log.lines().collect::<Vec<_>>(), lines[3..], "{log}");
    assert!(sources() == trained, "other functions were compiled");
    let again = fs::read_to_string(project.dir.path().join("app/requests")).expect("requests");
    assert_eq!(again, requests);
}

#[cfg(unix)]
#[test]
fn a_failed_training_stops_the_build() {
    let project = TrainedProject::new(TRAINED_APP);
    let script = project.dir.path().join("app/fails.php");
    fs::write(&script, "<?php exit(3);").expect("script");
    for (arguments, expected) in [
        (
            ["--train", "/broken"],
            "training route `/broken` answered 500",
        ),
        (
            ["--train", "/missing"],
            "training route `/missing` answered 404",
        ),
        (["--train", "404:/ok"], "`/ok` answered 200 instead of 404"),
        (
            ["--train-script", "fails.php"],
            "fails.php` ended with exit status: 3",
        ),
    ] {
        let (built, messages, log) = project.build(&arguments);
        assert!(
            !built && messages.contains(expected),
            "{arguments:?}: {messages}"
        );
        assert_eq!(log, "", "{arguments:?} reached the compiler");
        assert!(!project.dir.path().join("app/var/phera/app").exists());
    }
}

#[cfg(unix)]
#[test]
fn training_without_its_tool_stops_before_the_routes_run() {
    let project = TrainedProject::new(TRAINED_APP);
    let root = project.dir.path();
    fs::remove_file(root.join("rust/bin/llvm-profdata")).expect("remove the tool");
    let (built, messages, log) = project.build(&["--train", "/ok"]);
    assert!(!built, "{messages}");
    assert!(messages.contains("`rustup component add llvm-tools`"));
    assert_eq!(log, "", "reached the compiler");
    assert!(!root.join("app/requests").exists(), "a route ran");
}

/// The stand-in for Cargo above accepts any crate. This asks the real one.
#[cfg(unix)]
#[test]
fn cargo_reads_the_generated_crate_with_its_linked_sources() {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::write(dir.path().join("app.php"), "<?php echo 1;").expect("script");
    let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let built = Command::new(phera_bin())
        .current_dir(dir.path())
        .env("PHERA_WORKSPACE_ROOT", sources)
        .args(["build", "--emit-rust-only", "--native-out", "crate"])
        .args(["--target", "cli", "app.php"])
        .output()
        .expect("run phera build");
    assert!(built.status.success(), "{built:?}");
    let generated = dir.path().join("crate");
    assert!(generated.join("phera").is_symlink());

    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let read = Command::new(cargo)
        .current_dir(&generated)
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(["--filter-platform", host_target()])
        .output()
        .expect("run cargo metadata");
    let messages = String::from_utf8_lossy(&read.stderr);
    assert!(read.status.success(), "{messages}");
}

#[cfg(unix)]
fn host_target() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "aarch64-apple-darwin",
        ("macos", _) => "x86_64-apple-darwin",
        (_, "aarch64") => "aarch64-unknown-linux-gnu",
        _ => "x86_64-unknown-linux-gnu",
    }
}

#[cfg(unix)]
#[test]
fn a_build_uses_the_runtime_profile_of_its_version() {
    let project = TrainedProject::new(TRAINED_APP);
    let bin = project.dir.path().join("bin");
    let notes = |messages: &str| {
        let notes = messages.lines().filter(|line| line.starts_with("note:"));
        notes.map(str::to_owned).collect::<Vec<_>>()
    };

    fs::write(bin.join("phera-runtime-0123456789abcdef.profdata"), "").expect("old profile");
    let (built, messages, log) = project.build(&[]);
    assert!(built && !log.contains("flag"), "{messages}{log}");
    let found = notes(&messages);
    assert_eq!(found.len(), 1, "{messages}");
    assert!(found[0].contains("another version of Rust or of the Phera sources"));

    let (built, messages, log) = project.build(&[
        "--train",
        "/ok",
        "--write-runtime-profile",
        bin.to_str().expect("path"),
    ]);
    assert!(built, "{messages}");
    assert_eq!(log.matches("cargo ").count(), 1, "{log}");
    assert!(log.contains("--no-function=phera_app"), "{log}");

    let (built, messages, log) = project.build(&[]);
    assert!(built && notes(&messages).is_empty(), "{messages}");
    assert!(log.contains("flag profile-use="), "{log}");
    assert!(log.contains("/bin/phera-runtime-"), "{log}");

    assert!(log.contains("-- -Clto=thin"), "{log}");

    let (built, messages, log) = project.build(&["--native-lto", "fat"]);
    assert!(
        built && log.contains("flag profile-use="),
        "{messages}{log}"
    );
    assert!(!log.contains("-Clto"), "{log}");

    for arguments in [["--no-profile", "--verify"], ["--native-lto", "off"]] {
        let (built, messages, log) = project.build(&arguments);
        assert!(built && !log.contains("flag"), "{messages}{log}");
        assert!(!log.contains("-Clto"), "{log}");
        assert!(notes(&messages).is_empty(), "{messages}");
    }
}
