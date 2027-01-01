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
        let compiled = |what: &str| log.matches(&format!("jit compile {what}")).count();
        assert_eq!(compiled("loop score @2 "), 1, "{log}");
        assert_eq!(compiled("score @0 "), 1, "{log}");
        assert_eq!(compiled(""), 2, "{log}");
        let ran = log.matches("jit exit loop score ").count();
        let ran = ran + log.matches("jit exit score ").count();
        assert!(ran >= 100, "{log}");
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

/// Native code outlives the request, and what it was made for does not. Each
/// request loads its files after the checkpoint and gives `Counter` and its
/// `Child` another meaning than the one before it, or finds one of the files
/// edited. The loops are in a file from before the checkpoint (`total`)
/// and in one from after it (`late`).
#[cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[test]
fn native_loops_with_calls_follow_the_files_of_each_request() {
    const INDEX: &str = r#"<?php
function total(object $c, int $n): int {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) { $sum = ($sum + $c->add($i) + $c->twice(2)) % 1000003; }
    return $sum;
}
function ticks(object $c, int $n): int {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) { $sum += $c->tick(2); }
    return $sum;
}
function makes(int $n): string {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $sum += $p->total(); }
    return $sum . json_encode($p) . '#' . spl_object_id($p);
}
function spare(): Spare { $o = new Spare; unset($o->gap); return $o; }
function keeps(int $n): string {
    $o = spare(); $q = null; $sum = 0;
    for ($i = 0; $i < $n; $i++) {
        $p = new Point($i); $sum += $p->total();
        $q = $o; $o = $q; $o->gap = $i;
    }
    return $sum . json_encode($o);
}
if (function_exists('Phera\\snapshot')) Phera\snapshot();
$file = $_GET['file'] ?? getenv('FILE');
require __DIR__ . '/late.php';
require __DIR__ . "/$file.php";
require __DIR__ . '/child.php';
$c = new Child;
$gone = $heard = 0;
echo total($c, 3000), '/', $c->get(), '/', late($c, 3000), '/', ticks($c, 6000), '/', makes(3000), '/', keeps(3000), $heard, '/', $c->own, '/', $gone, '/', json_encode($c);
"#;
    const LATE: &str = r#"<?php
function step(int $v): int { return ($v * 3 + 1) % 4001; }
function late(Counter $c, int $n): int {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) { $sum = step($sum) + $c->add(1); }
    return $sum + $c->get();
}
"#;
    // One file, but its `$own` comes after what the parent of this request has.
    // `tick` is the same code each time and finds it in another place.
    // Tier 2 leaves `tick`, and the loop then rests for up to 4096 rounds. So
    // `ticks` has more of them.
    const CHILD: &str = r#"<?php
class Child extends Counter {
    public int $own = 0;
    public function twice(int $by): int { $this->own++; return $this->add($by) + parent::get(); }
    public function tick(int $by): int { $this->own += $by; return $this->own & 3; }
}
"#;
    const ONE: &str = r#"<?php
class Counter {
    protected int $value = 0;
    public function add(int $by): int { $this->value = ($this->value + $by) % 1009; return $this->value; }
    public function get(): int { return $this->value; }
}
class Point {
    public int $n = 1;
    public function __construct(public int $x) { $this->n += $x & 1; }
    public function total(): int { return $this->x * $this->n; }
}
class Spare {
    public $gap = 1;
}
"#;
    const TWO: &str = r#"<?php
class Counter {
    public int $other = 5;
    public ?int $last = null;
    protected int $value = 1;
    public function get(): int { return $this->value * 2 + $this->other; }
    public function add(int $by): int {
        $this->other = $by & 7;
        $this->last = $this->value;
        return $this->value = ($this->value * 3 + $by) % 2003;
    }
}
class Point {
    public ?int $z = null;
    public int $x = 0;
    protected int $n = 2;
    public function __construct(int $x) { $this->x = $x + 1; }
    public function total(): int { return $this->x + $this->n; }
}
class Spare {
    public ?int $other = 2;
    public ?int $gap = 1;
}
"#;
    let edited = ONE
        .replace(
            "($this->value + $by) % 1009",
            "($this->value + $by + 3) % 907",
        )
        .replace(
            "protected int $value = 0;",
            "public int $first = 9; protected int $value = 0;",
        )
        .replace("public int $n = 1;", "public int $n = 3;")
        .replace(
            "class Spare {",
            "class Spare {\n    public function __set($name, $value) { $GLOBALS['heard']++; }",
        )
        .replace(
            "public function total()",
            "public function __destruct() { $GLOBALS['gone']++; }\n    public function total()",
        );
    let trace = tempfile::NamedTempFile::new().unwrap();
    let served = Served::start_with_env(
        "jit-calls-per-request",
        1,
        &[
            ("index.php", INDEX),
            ("late.php", LATE),
            ("child.php", CHILD),
            ("one.php", ONE),
            ("two.php", TWO),
        ],
        "index.php",
        &["-d", "opcache.revalidate_freq=0"],
        trace.reopen().unwrap().into(),
        &[("PHERA_JIT", "1"), ("PHERA_JIT_TRACE", "1")],
    );
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP 8.5 required");
    let expected = |file: &str| {
        let out = std::process::Command::new(&php)
            .args(["-n", "index.php"])
            .env("FILE", file)
            .current_dir(&served.root)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let log = || std::fs::read_to_string(trace.path()).unwrap();
    // How many loops were made, and how often one was run.
    let native =
        |what: &str, name: &str| log().matches(&format!("jit {what} loop {name} @")).count();
    let ask = |file: &str, answer: &str, times: usize| {
        for _ in 0..times {
            assert_eq!(
                served.get(&format!("/?file={file}")),
                (200, answer.to_owned()),
                "{file}"
            );
        }
    };

    let (one, two) = (expected("one"), expected("two"));
    assert_ne!(one, two);
    for (file, answer) in [("one", &one), ("two", &two), ("one", &one)] {
        let made = native("compile", "total") + native("compile", "late");
        let ran =
            ["total", "late", "ticks", "makes", "keeps"].map(|name| (name, native("exit", name)));
        ask(file, answer, 12);
        assert!(
            native("compile", "total") + native("compile", "late") > made,
            "{}",
            log()
        );
        // The first requests of a file can be too early for native code.
        for (name, before) in ran {
            let now = native("exit", name);
            assert!(now >= before + 8, "{name} {file} {}", log());
        }
    }

    std::fs::write(served.root.join("one.php"), &edited).unwrap();
    let new = expected("one");
    assert_ne!(new, one);
    let ran = native("exit", "total");
    ask("one", &new, 12);
    assert!(native("exit", "total") >= ran + 8, "{}", log());

    // Another file each time, until the loops are no longer compiled again.
    for _ in 0..24 {
        ask("two", &two, 1);
        ask("one", &new, 1);
    }
    let made = native("compile", "total");
    ask("two", &two, 2);
    ask("one", &new, 2);
    assert_eq!(native("compile", "total"), made, "{}", log());
}
