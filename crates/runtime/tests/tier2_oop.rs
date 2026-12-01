//! Tier-2 OOP parity tests covering:
//! - LIFO `spl_object_id`, `WeakReference`, `WeakMap`, and nested drop order
//!   under object-shell recycling
//! - `require` files running in Tier 2 with caller dynamic variables and references
//! - Borrowed `$this` across nested method calls and mid-method deopt

use phera_runtime::Runtime;
use tempfile::tempdir;

fn run_file(code: &str) -> String {
    let dir = tempdir().unwrap();
    let script = dir.path().join("test.php");
    std::fs::write(&script, code).unwrap();
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    assert_eq!(
        result.status,
        0,
        "unexpected non-zero status: {}",
        String::from_utf8_lossy(&result.output)
    );
    String::from_utf8(result.output).unwrap()
}

#[test]
fn tier2_object_recycling_preserves_spl_object_id_weakref_and_weakmap() {
    let out = run_file(
        r#"<?php
class Boxed {
    public function __construct(public mixed $inner = null) {}
}
class Other {
    public int $v = 1;
}
function check_ids(): string {
    $ids = [];
    $a = null;
    for ($i = 0; $i < 6; $i++) {
        $a = new Boxed($i);
        $ids[] = spl_object_id($a);
    }
    // `$a = new Boxed` evaluates RHS before overwriting `$a`, so adjacent IDs
    // must alternate (id1, id2, id1, id2, id1, id2).
    $alternates = ($ids[0] !== $ids[1])
        && ($ids[0] === $ids[2])
        && ($ids[1] === $ids[3])
        && ($ids[0] === $ids[4])
        && ($ids[1] === $ids[5]);

    // Cross-class LIFO: dropping `$a` then allocating `Other` reuses `$a`'s ID.
    $last_a = spl_object_id($a);
    $a = null;
    $b = new Other();
    $cross_ok = (spl_object_id($b) === $last_a);

    // Mixed Tier-2 drop + nested/direct drop LIFO ordering.
    $x = new Boxed(1);
    $y = new Boxed(2);
    $x_id = spl_object_id($x);
    $y_id = spl_object_id($y);
    $x = null;
    $y = null;
    $r1 = new Boxed(3);
    $r2 = new Boxed(4);
    $lifo_ok = (spl_object_id($r1) === $y_id) && (spl_object_id($r2) === $x_id);

    // WeakReference must NOT stay alive if a shell is recycled.
    $w_obj = new Boxed(1);
    $wr = WeakReference::create($w_obj);
    for ($i = 0; $i < 4; $i++) {
        $w_obj = new Boxed($i + 2);
    }
    $wr_dead = ($wr->get() === null);

    // WeakMap entry must vanish when key is overwritten, and must not leak to
    // the next instance.
    $wm = new WeakMap();
    $k = new Boxed(10);
    $wm[$k] = 'secret';
    for ($i = 0; $i < 4; $i++) {
        $k = new Boxed($i + 20);
    }
    $wm_ok = (count($wm) === 0) && !isset($wm[$k]);

    // Nested drop order: freeing `$outer` drops `$inner` first, then `$outer`,
    // so the next `new` gets `$outer`'s ID (PHP LIFO).
    $outer = new Boxed(new Boxed(null));
    $outer_id = spl_object_id($outer);
    $outer = null;
    $reused = new Boxed(null);
    $nested_ok = (spl_object_id($reused) === $outer_id);

    return ($alternates ? '1' : '0')
        . ($cross_ok ? '1' : '0')
        . ($lifo_ok ? '1' : '0')
        . ($wr_dead ? '1' : '0')
        . ($wm_ok ? '1' : '0')
        . ($nested_ok ? '1' : '0');
}
echo check_ids(), "\n";
"#,
    );
    assert_eq!(out, "111111\n");
}

#[test]
fn tier2_require_preserves_caller_dynamic_vars_and_references() {
    let dir = tempdir().unwrap();
    let child = dir.path().join("child.php");
    let main = dir.path().join("main.php");
    std::fs::write(
        &child,
        r#"<?php
class Counter {
    public function __construct(public int $n = 0) {}
    public function add(int $v): void { $this->n += $v; }
}
$c = new Counter();
for ($i = 1; $i <= 50; $i++) {
    $c->add($i);
    $shared += 1;
}
$child_result = $c->n;
"#,
    )
    .unwrap();
    std::fs::write(
        &main,
        r#"<?php
$caller_only = 42;
$shared = 100;
$alias =& $shared;
require __DIR__ . '/child.php';
echo $caller_only, ':', $shared, ':', $alias, ':', $child_result, "\n";
"#,
    )
    .unwrap();
    let result = Runtime::new()
        .run_file_blocking(&main, &[], None)
        .expect("run");
    assert_eq!(result.status, 0);
    assert_eq!(
        String::from_utf8(result.output).unwrap(),
        "42:150:150:1275\n"
    );
}

#[test]
fn late_static_binding_does_not_leak_called_class_across_frames() {
    let out = run_file(
        r#"<?php
class Arr {
    public static function exists($a, $k) { return true; }
    public static function forget(&$array, $keys) {
        foreach ((array) $keys as $key) {
            if (static::exists($array, $key)) {
                unset($array[$key]);
                continue;
            }
        }
    }
    public static function except($array, $keys) {
        static::forget($array, $keys);
        return $array;
    }
}
class Coll {
    public function __construct(public array $items) {}
    public static function range(int $a, int $b): static {
        return new static([$a, $b]);
    }
}
class Model {
    public static $wrong = 0;
    protected static $cache;
    public static function __callStatic($n, $a) { static::$wrong++; return false; }
    protected static function cache() { return static::$cache ??= new WeakMap(); }
    protected static function stack($o): array { return static::cache()->offsetExists($o) ? [] : []; }
    protected static function tagged(int $x): string { return static::class . ':' . $x; }
    public function run() {
        $a = Arr::except(static::stack($this), 'h');
        $t = static::tagged(1);
        $c = Coll::range(1, 2);
        return [$a, $t, get_class($c)];
    }
}
class Chirp extends Model {}
$c = new Chirp();
$last = null;
for ($i = 0; $i < 100; $i++) {
    $last = $c->run();
}
echo Model::$wrong, ':', $last[1], ':', $last[2], "\n";
"#,
    );
    assert_eq!(out, "0:Chirp:1:Coll\n");
}
