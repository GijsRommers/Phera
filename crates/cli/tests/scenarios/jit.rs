use super::super::Served;

#[test]
fn jit_worker_reuses_code_without_snapshot_state() {
    let site = r#"<?php
class Boxed {
    public static int $calls = 0;
    public int $n = 0;
}
class Guard {
    public function __destruct() { echo "drop"; }
}
function score(int $seed, int $n) {
    for ($i = 0; $i < $n; ++$i) {
        $seed += $i % 7;
    }
    return $seed;
}
$box = new Boxed;
$total = 0;
$alias =& $total;
$apply = function($n) use (&$alias, $box) { $alias += $n; $box->n++; };
Phera\snapshot();
$n = (int) $_GET['n'];
$guard = new Guard;
$apply($n);
echo ++Boxed::$calls, '/', $box->n, '/', $total, '/', $_SERVER['CUSTOM'] ?? '-', '/';
$_SERVER['CUSTOM'] = $n;
try {
    echo score($n, 4096), '/';
    if ($n % 2) throw new Exception('odd');
} catch (Exception $e) { echo $e->getMessage(); }
unset($guard);
"#;
    let trace = tempfile::NamedTempFile::new().unwrap();
    let served = Served::start_with_env(
        "jit-snapshot",
        1,
        &[("public/index.php", site)],
        "public/index.php",
        &["-d", "opcache.validate_timestamps=0"],
        trace.reopen().unwrap().into(),
        &[("PHERA_JIT", "1"), ("PHERA_JIT_TRACE", "1")],
    );
    let sum: i32 = (0..4096).map(|i| i % 7).sum();
    for i in 0..128 {
        let n = (i * 17) % 37;
        let odd = if n % 2 == 1 { "odd" } else { "" };
        assert_eq!(
            served.get(&format!("/?n={n}")),
            (200, format!("1/1/{n}/-/{}/{odd}drop", n + sum))
        );
    }
    #[cfg(all(
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    {
        let log = std::fs::read_to_string(trace.path()).unwrap();
        // Once from inside the running loop, and once from the start, which
        // needs more calls. No request compiles again.
        assert_eq!(log.matches("jit compile score @2 ").count(), 1, "{log}");
        assert_eq!(log.matches("jit compile score @0 ").count(), 1, "{log}");
        assert_eq!(log.matches("jit compile ").count(), 2, "{log}");
        assert!(log.matches("jit exit score ").count() >= 100, "{log}");
    }
}

#[test]
fn server_compiles_at_run_time_only_when_asked() {
    let site = r#"<?php
function score(int $seed, int $n) {
    for ($i = 0; $i < $n; ++$i) {
        $seed += $i % 7;
    }
    return $seed;
}
echo score((int) $_GET['n'], 4096);
"#;
    let trace = tempfile::NamedTempFile::new().unwrap();
    let served = Served::start_with_env(
        "jit-default",
        1,
        &[("public/index.php", site)],
        "public/index.php",
        &["-d", "opcache.validate_timestamps=0"],
        trace.reopen().unwrap().into(),
        &[("PHERA_JIT_TRACE", "1")],
    );
    let sum: i32 = (0..4096).map(|i| i % 7).sum();
    for n in 0..64 {
        assert_eq!(
            served.get(&format!("/?n={n}")),
            (200, (n + sum).to_string())
        );
    }
    let log = std::fs::read_to_string(trace.path()).unwrap();
    assert!(!log.contains("jit compile"), "{log}");
}

/// Tier 2 cannot run `rows`, and the VM comes back to it in its loop for each
/// row. Its loop is too short for native code, so nothing may ask for that.
#[test]
fn short_loops_with_slow_steps_do_not_look_for_native_code() {
    let site = r#"<?php
function rows(array $rows): void {
    usort($rows, static fn($a, $b) => strcmp($a['text'], $b['text']));
    header('X-Rows: ' . count($rows));
    foreach ($rows as $row) {
        echo $row['id'], ' ', htmlspecialchars($row['text']), "\n";
    }
}
rows([['id' => 1, 'text' => '<b>'], ['id' => 2, 'text' => '<a>'], ['id' => 3, 'text' => '<c>']]);
"#;
    let trace = tempfile::NamedTempFile::new().unwrap();
    let served = Served::start_with_env(
        "jit-short-loop",
        1,
        &[("public/index.php", site)],
        "public/index.php",
        &["-d", "opcache.validate_timestamps=0"],
        trace.reopen().unwrap().into(),
        &[("PHERA_JIT", "1"), ("PHERA_JIT_TRACE", "1")],
    );
    for _ in 0..64 {
        assert_eq!(
            served.get("/"),
            (200, "2 &lt;a&gt;\n1 &lt;b&gt;\n3 &lt;c&gt;\n".to_owned())
        );
    }
    let log = std::fs::read_to_string(trace.path()).unwrap();
    assert!(!log.contains(" rows @"), "{log}");
}
