//! Exercise the package as an executable. Only code from the package itself
//! writes the `aot exit` lines that these tests look for.
#![forbid(unsafe_code)]
#![cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use std::fs;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Output};
use std::time::{Duration, Instant};

const PHERA: &str = env!("CARGO_BIN_EXE_phera");

fn command(root: &Path, exe: impl AsRef<Path>) -> Command {
    let mut cmd = Command::new(exe.as_ref());
    cmd.current_dir(root)
        .env_remove("PHERA_JIT")
        .env("PHERA_AOT_TRACE", "1")
        .env("PATH", "");
    cmd
}

fn ok(cmd: &mut Command) -> Output {
    let out = cmd.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    out
}

// Even after a child exits or we close our writer, a parallel test's child
// or deferred kernel cleanup can briefly hold the executable busy. Retry only
// that transient `ETXTBSY` failure.
fn retry_executable_busy<T>(mut op: impl FnMut() -> std::io::Result<T>) -> T {
    for _ in 0..50 {
        match op() {
            Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                std::thread::sleep(Duration::from_millis(10));
            }
            result => return result.unwrap(),
        }
    }
    op().unwrap()
}

fn run_rewritten_package(cmd: &mut Command) -> Output {
    retry_executable_busy(|| cmd.output())
}

fn open_package_for_rewrite(path: &Path, read: bool) -> fs::File {
    let mut options = fs::OpenOptions::new();
    options.read(read).write(true);
    retry_executable_busy(|| options.open(path))
}

#[test]
fn self_contained_side_exits_and_image_isolation() {
    let (script, expected) = include_str!("../../../tests/fixtures/jit/side-exits.phpt")
        .split_once("--FILE--\n")
        .unwrap()
        .1
        .split_once("--EXPECT--\n")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = root.join("app");
    fs::write(root.join("index.php"), script).unwrap();
    if let Some(php) = std::env::var_os("PHERA_PHP") {
        assert_eq!(
            ok(Command::new(php).arg(root.join("index.php"))).stdout,
            expected.as_bytes()
        );
    }
    for (backend, artifact) in [("--bytecode", "app.phb"), ("--explain", "app")] {
        let out = ok(command(root, PHERA).args([
            "build",
            backend,
            "--verify",
            "--target",
            "cli",
            "--entry",
            "index.php",
            "-o",
            artifact,
        ]));
        if artifact == "app" {
            let log = String::from_utf8_lossy(&out.stderr);
            assert!(
                log.contains("compiled ")
                    && log.contains("fallback ")
                    && log.contains("exception handlers")
                    && log.contains("functions compiled")
                    && log.contains("left to VM")
                    && log.contains("% compiled"),
                "{log}"
            );
        }
    }
    fs::remove_file(root.join("index.php")).unwrap();
    for external in [false, true] {
        let mut cmd = command(root, &app);
        if external {
            cmd.args(["run", "--image", "app.phb"]);
        }
        let out = ok(&mut cmd);
        let trace = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.stdout, expected.as_bytes(), "{trace}");
        assert_eq!(
            trace
                .lines()
                .any(|line| line.starts_with("aot exit spin ") && !line.ends_with("work=0")),
            !external,
            "{trace}"
        );
        assert!(!external || !trace.contains("aot exit"), "{trace}");
    }
    let out = ok(command(root, &app).env("PHERA_JIT", "0"));
    let trace = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.stdout, expected.as_bytes(), "{trace}");
    assert!(!trace.contains("aot exit"), "{trace}");
    // Damage the checksum without changing executable permissions.
    let mut file = open_package_for_rewrite(&app, true);
    file.seek(SeekFrom::End(-1)).unwrap();
    let mut b = [0];
    file.read_exact(&mut b).unwrap();
    file.seek(SeekFrom::End(-1)).unwrap();
    file.write_all(&[b[0] ^ 1]).unwrap();
    drop(file);
    let out = run_rewritten_package(&mut command(root, app));
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("checksum mismatch"),
        "{out:?}"
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn hot_calls_order_text_without_dropping_cold_code() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let script = r#"<?php
function plain($x) { return (((($x + 1) * 2) + 3) * 4) + 5; }
function cold($x) { for ($i = 0; $i < 3; ++$i) $x = ($x + 1) * 2 + 3; return $x; }
function hot($x) { for ($i = 0; $i < 3; ++$i) $x = ($x + 1) * 2 + 4; return $x; }
function walk($a) { $s = 0; foreach ($a as $v) $s += $v * 3; return $s; }
echo hot(1), " ", cold(2), " ", plain(2), " ", walk([1, 2, 3]);
"#;
    fs::write(root.join("index.php"), script).unwrap();
    let hash = phera_aot::blake2b_128(script.as_bytes())
        .map(|b| format!("{b:02x}"))
        .concat();
    fs::write(
        root.join("order.json"),
        format!(r#"[{{"source_hash":"{hash}","ordinal":3,"calls":99}}]"#),
    )
    .unwrap();
    let out = ok(command(root, PHERA).args([
        "build",
        "--cranelift",
        "--explain",
        "--aot-order",
        "order.json",
        "--target",
        "cli",
        "-o",
        "app",
    ]));
    let log = String::from_utf8_lossy(&out.stderr);
    let entries: Vec<_> = log.lines().filter(|l| l.starts_with("compiled ")).collect();
    // Each function has an entry at its start and one at its loop.
    let [first, second, third, fourth, fifth, ..] = entries[..] else {
        panic!("{log}")
    };
    assert!(
        first.contains(" hot @0") && first.contains("offset=0"),
        "{log}"
    );
    assert!(second.contains(" hot @"), "{log}");
    assert!(
        third.contains(" cold @0") && fourth.contains(" cold @"),
        "{log}"
    );
    // What comes before a `foreach` leads into its loop.
    assert!(fifth.contains(" walk @0"), "{log}");
    // Without a loop the way into native code and out again costs more.
    assert!(
        log.lines()
            .any(|l| l.contains(" plain @0") && l.contains("no loop to repay")),
        "{log}"
    );
    assert_eq!(
        ok(&mut command(root, root.join("app"))).stdout,
        b"50 51 41 18"
    );
}

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn memory(pid: u32) -> (Vec<String>, usize) {
    let maps = fs::read_to_string(format!("/proc/{pid}/maps")).unwrap();
    let mut rx = Vec::new();
    for line in maps.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields[4] == "0" {
            assert_ne!(fields[1], "rwxp", "{line}");
            if fields[1] == "r-xp" && fields.len() == 5 {
                rx.push(line.to_owned());
            }
        }
    }
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    (rx, rss)
}

#[test]
fn workers_share_one_rx_mapping_and_reset_request_state() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("public")).unwrap();
    fs::write(
        root.join("public/index.php"),
        r#"<?php
function spin($n) {
    $s = 0;
    for ($i = 0; $i < $n; ++$i) { $s += $i % 7; }
    return $s;
}
function render() {
    static $calls = 0;
    echo ++$calls, " ", spin(30000);
}
render();
"#,
    )
    .unwrap();
    ok(command(root, PHERA).args(["build", "-o", "app"]));
    let startup = root.join("startup.log");
    let log = root.join("server.log");
    let mut server = Server(
        command(root, root.join("app"))
            .args([
                "serve",
                "--listen",
                "127.0.0.1:0",
                "--workers",
                "2",
                "public",
            ])
            .stdout(fs::File::create(&startup).unwrap())
            .stderr(fs::File::create(&log).unwrap())
            .spawn()
            .unwrap(),
    );
    let deadline = Instant::now() + Duration::from_secs(30);
    // Use the address the server actually bound. Reserving and releasing
    // a port before spawn lets another process take it in between.
    let addr: SocketAddr = loop {
        let banner = fs::read_to_string(&startup).unwrap();
        if let Some((_, rest)) = banner.split_once(" on http://")
            && let Some((addr, _)) = rest.split_once(" with ")
        {
            break addr.parse().unwrap();
        }
        assert!(
            server.0.try_wait().unwrap().is_none() && Instant::now() < deadline,
            "{banner}{}",
            fs::read_to_string(&log).unwrap()
        );
        std::thread::sleep(Duration::from_millis(25));
    };
    let request = || {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream
            .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        assert!(
            reply.starts_with("HTTP/1.1 200") && reply.ends_with("1 89995"),
            "{reply}"
        );
    };
    for _ in 0..10 {
        request();
    }
    let before = memory(server.0.id());
    assert_eq!(before.0.len(), 1, "{before:?}");
    for _ in 0..100 {
        request();
    }
    let after = memory(server.0.id());
    assert_eq!(before.0, after.0);
    assert!(after.1 <= before.1 + 32 * 1024, "{before:?} -> {after:?}");
    let trace = fs::read_to_string(log).unwrap();
    assert!(
        trace
            .lines()
            .any(|l| l.starts_with("aot exit spin ") && !l.ends_with("work=0")),
        "{trace}"
    );
}

#[test]
fn sealed_calls_and_fixed_slots_keep_runtime_guards() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("counter.php"),
        r#"<?php
final class Counter {
    public function __construct(public readonly int $step) {}
    public function add(int $x): int { return $x + 3; }
}
"#,
    )
    .unwrap();
    let script = r#"<?php
require __DIR__ . '/counter.php';
function transform(Counter $c, int $x) {
    for ($i = 0; $i < 3; ++$i) $x = (($c->step + $c->add($x)) * 2 + 5) * 3;
    return $x;
}
function twice(int $x): int { return $x * 2; }
function forward(int $x): int { return twice($x); }
function scale(int $x) {
    for ($i = 0; $i < 3; ++$i) $x = (((forward($x) + 1) * 2) + 3) * 4;
    return $x;
}
$c = new Counter(7);
for ($i = 0; $i < 40; ++$i) echo transform($c, $i), " ", scale($i), "\n";
try { echo transform($c, PHP_INT_MAX); }
catch (TypeError $e) { echo $e->getMessage(), "\n"; }
"#;
    fs::write(root.join("index.php"), script).unwrap();
    let reference = ok(command(root, PHERA).arg("index.php").env("PHERA_JIT", "0"));
    if let Some(php) = std::env::var_os("PHERA_PHP") {
        assert_eq!(
            ok(Command::new(php).arg(root.join("index.php"))).stdout,
            reference.stdout
        );
    }
    let out = ok(command(root, PHERA).args([
        "build",
        "--explain",
        "--mode",
        "strict",
        "--target",
        "cli",
        "--verify",
        "-o",
        "app",
    ]));
    let log = String::from_utf8_lossy(&out.stderr);
    assert!(
        log.lines()
            .any(|line| line.contains(" transform @0") && line.contains("methods=1 fixed-slots=1")),
        "{log}"
    );
    assert!(
        log.lines()
            .any(|line| line.contains(" scale @0") && line.contains("direct=1")),
        "{log}"
    );
    let out = ok(&mut command(root, root.join("app")));
    let exits = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.stdout, reference.stdout, "{exits}");
    for name in ["transform", "scale"] {
        assert!(
            exits
                .lines()
                .any(|line| line.starts_with(&format!("aot exit {name} "))
                    && !line.ends_with("work=0")),
            "{log}\n{exits}"
        );
    }
}

/// The start of these functions has no native code. Tier 2 runs `build` and
/// not `late`. The loops of both still get native code once they have run for
/// a while.
#[test]
fn a_loop_after_other_code_runs_native() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("index.php"),
        r#"<?php
function late($n) {
    $o = new stdClass;
    $o->s = 1;
    $s = 0;
    for ($i = 0; $i < $n; ++$i) { $s += $i % 7; }
    $o->s += $s;
    return $o->s;
}
function build($n) {
    $list = [];
    for ($i = 0; $i < $n; ++$i) { $list[] = $i * 2; }
    return $list;
}
echo late(3), " ", late(30000), " ", count(build(3)), " ", array_sum(build(1000));
"#,
    )
    .unwrap();
    ok(command(root, PHERA).args(["build", "--target", "cli", "-o", "app"]));
    let out = ok(&mut command(root, root.join("app")));
    assert_eq!(out.stdout, b"4 89996 3 999000");
    let trace = String::from_utf8_lossy(&out.stderr);
    for name in ["late", "build"] {
        assert!(
            trace
                .lines()
                .any(|line| line.starts_with(&format!("aot exit {name} "))
                    && !line.ends_with("work=0")),
            "{name}: {trace}"
        );
    }
}

#[test]
fn default_output_and_invalid_options_keep_existing_packages_intact() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("index.php"), "<?php echo 42;").unwrap();
    ok(command(root, PHERA).args(["build", "--verify", "index.php"]));
    assert!(!root.join("var/phera/app.phb").exists());
    let app = root.join("var/phera/app");
    assert_eq!(ok(&mut command(root, &app)).stdout, b"42");
    fs::write(root.join("bad.json"), r#"{"functions":[{"ordinal":1}]}"#).unwrap();
    for args in [
        &["--cranelift", "--bytecode"][..],
        &["--bytecode", "--explain"],
        &["--phb", "--cranelift"],
        &["--explain", "--no-native"],
        &["--no-native", "--aot-order", "bad.json"],
        &["--aot-order", "bad.json"],
    ] {
        let out = command(root, PHERA)
            .arg("build")
            .args(args)
            .arg("index.php")
            .output()
            .unwrap();
        assert!(!out.status.success(), "{out:?}");
        assert_eq!(ok(&mut command(root, &app)).stdout, b"42");
    }
}

#[test]
fn damaged_strict_package_never_runs_source_as_the_cli() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = root.join("app");
    fs::write(root.join("index.php"), "<?php echo 'packaged';").unwrap();
    ok(command(root, PHERA).args(["build", "--mode", "strict", "-o", "app", "index.php"]));
    fs::write(root.join("index.php"), "<?php echo 'source';").unwrap();
    let run = || run_rewritten_package(command(root, &app).args(["run", "index.php"]));
    assert_eq!(run().stdout, b"packaged");

    let reject = || {
        let out = run();
        assert!(!out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("corrupt or truncated package"),
            "{out:?}"
        );
    };
    let length = fs::metadata(&app).unwrap().len();
    let runtime = fs::metadata(PHERA).unwrap().len();
    assert!(runtime < length - 56);
    // Alter only the footer magic, which the regular loader uses to
    // distinguish the unpackaged CLI. Restore it before testing truncation.
    let write_magic = |magic: &[u8]| {
        let mut file = open_package_for_rewrite(&app, false);
        file.seek(SeekFrom::End(-56)).unwrap();
        file.write_all(magic).unwrap();
    };
    write_magic(b"BROKEN!!");
    reject();
    write_magic(b"PHERA-AO");
    assert_eq!(run().stdout, b"packaged");
    for size in [length - 1, length - 56, runtime] {
        open_package_for_rewrite(&app, false).set_len(size).unwrap();
        reject();
    }
}
