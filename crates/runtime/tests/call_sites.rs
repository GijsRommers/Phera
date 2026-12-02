//! Static calls, function calls and `new` whose arguments are locals,
//! literals or property reads get a call site marker, and the loop runs the
//! call written out after it in one step. A program must see what PHP
//! shows: the callee is found before an argument runs, late static binding,
//! autoloading on the first run, a function of the namespace declared after
//! a call site first ran, references, coercions, visibility, constructors
//! and destructors in order, and the errors.

use phera_runtime::Runtime;

const SCRIPT: &str = r#"<?php
namespace App;

set_error_handler(function ($no, $message, $file, $line) {
    echo "warning: $message @$line\n";
    return true;
});
spl_autoload_register(function ($class) {
    echo "autoload $class\n";
    if ($class === 'App\\Late') {
        eval('namespace App; class Late { public function __construct(public int $n = 7) { echo "Late {$this->n}\n"; } public static function twice(int $n): int { return 2 * $n; } }');
    }
});

function effect($value) { echo "effect $value\n"; return $value; }

class Base {
    public static function make(int $a, int $b = 10): string { return static::class . " $a $b"; }
    public static function who($x) { return static::class . ":$x"; }
    public static function viaSelf($x) { return self::who($x) . ' ' . static::who($x) . ' ' . parent_free($x); }
    public static function half(float $f): float { return $f / 2; }
    public static function bump(int &$x): void { $x++; }
    public static function many(...$items): int { return count($items); }
    private static function secret($x) { return "secret $x"; }
    public static function callsSecret($x) { return self::secret($x); }
    public function instance($x) { return get_class($this) . " instance $x"; }
    public function viaStaticSyntax($x) { return self::instance($x) . ' / ' . static::instance($x); }
    public static function strictly(string $s): string { return "<$s>"; }
}
function parent_free($x) { return "pf$x"; }
class Child extends Base {
    public static function who($x) { return 'child ' . parent::who($x); }
}
abstract class Shape { abstract public static function area(int $x): int; public static function call($x) { return static::area($x); } }

// Static calls.
$i = 3; $s = 'str';
echo Base::make($i), ' | ', Base::make($i, 4), ' | ', Child::make(1, 2), "\n";
for ($k = 0; $k < 3; $k++) { echo Base::viaSelf($k), ' || ', Child::viaSelf($k), "\n"; }
echo Base::half($i), "\n";
Base::bump($i); echo "bumped $i\n";
echo Base::many($i, 1, 'x', null), "\n";
echo Base::callsSecret($s), "\n";
try { echo Base::secret($s); } catch (\Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo Base::make('three'); } catch (\TypeError $e) { echo 'TypeError: ', strtok($e->getMessage(), ','), "\n"; }
echo Base::make('5'), "\n";
try { echo Base::missing($undefinedStatic); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { echo Nope::missing($undefinedClass); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { echo Shape::call(2); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
echo Base::make($undefinedArg ?? 1), "\n";
echo Base::who($undefinedLocal), "\n";
echo (new Child)->viaStaticSyntax($i), "\n";
echo Late::twice($i), "\n";
echo Late::twice($i), "\n";
echo Base::strictly($i), "\n";
try { echo Base::make(effect(1), effect(2)), "\n"; } catch (\Error $e) {}
try { Base::make($i, $i, $i); echo "extra ok\n"; } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { Base::make(); } catch (\ArgumentCountError $e) { echo strtok($e->getMessage(), ","), "\n"; }

// Function calls (declared late, so not linked at compile time).
if (true) {
    function late($a, $b = 'def') { return "late $a $b"; }
    function byRef(&$x, $y) { $x .= $y; }
    function typed(int $n, ?string $t = null): string { return "typed $n " . var_export($t, true); }
}
echo late($i), ' ', late($i, 'x'), ' ', late(null, 2.5), "\n";
byRef($s, '!'); echo $s, "\n";
echo typed($i), ' ', typed('4', 't'), "\n";
try { typed('x'); } catch (\TypeError $e) { echo 'TypeError: ', strtok($e->getMessage(), ','), "\n"; }
try { undefined_function($undefinedFn, effect('never')); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
echo strtoupper($s), ' ', str_repeat('ab', '3'), ' ', implode(',', [1, 2]), "\n";
$list = [3, 1, 2]; sort($list); echo implode(',', $list), "\n";
array_push($list, 9, 8); echo implode(',', $list), "\n";
echo late($undefinedForLate), "\n";
function shadowCheck($v) { return strrev($v); }
echo shadowCheck('abc'), "\n";
function strrev($v) { return "mine $v"; }
echo shadowCheck('abc'), "\n";
function freshCheck($v) { return \App\strrev($v) . ' ' . strrev($v); }
echo freshCheck('xyz'), "\n";

// New.
class Point { public function __construct(public int $x, public int $y = 0) {} }
class NoCtor { public $v = 1; }
class Dtor { public function __construct(public string $name) { echo "make $name\n"; } public function __destruct() { echo "drop {$this->name}\n"; } }
abstract class Abs { public function __construct($x) {} }
class Hidden { private function __construct($x) {} public static function make($x) { return new self($x); } }
class RefCtor { public function __construct(&$x) { $x = 'changed'; } }
class Factory { public static function make($a) { return new static($a); } public function __construct(public $a) {} }
class SubFactory extends Factory {}
$p = new Point($i, 2); echo $p->x, ',', $p->y, "\n";
$p = new Point($i); echo $p->x, ',', $p->y, "\n";
try { new Point('bad'); } catch (\TypeError $e) { echo 'TypeError: ', strtok($e->getMessage(), ','), "\n"; }
$n = new NoCtor($undefinedNoCtor, effect('noctor')); echo get_class($n), "\n";
$d = new Dtor('first'); $d = new Dtor('second'); unset($d);
for ($k = 0; $k < 2; $k++) { $tmp = new Dtor("loop$k"); }
unset($tmp);
try { new Abs(1); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { new Hidden(1); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
echo get_class(Hidden::make(1)), "\n";
$r = 'orig'; new RefCtor($r); echo $r, "\n";
echo get_class(Factory::make(1)), ' ', get_class(SubFactory::make(2)), ' ', SubFactory::make(3)->a, "\n";
$l = new Late($i); $l = new Late();
try { new Missing($undefinedNew); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
$e = new \RuntimeException('msg', 3); echo $e->getMessage(), $e->getCode(), "\n";
$ao = new \ArrayObject([1, 2]); echo count($ao), "\n";
function inTry($i) {
    try { $x = new Point($i, 'no'); } catch (\TypeError $e) { $x = new Point($i, 5); } finally { echo "finally ", late($i), "\n"; }
    return $x->y;
}
echo inTry(1), "\n";
function deep($n) { return $n === 0 ? 0 : 1 + deep(late_minus($n, 1)); }
function late_minus($a, $b) { return $a - $b; }
echo deep(50), "\n";
echo "end\n";
"#;

#[test]
fn call_sites_behave_as_in_php() {
    let Some(expected) = phera_extension_api::testing::oracle::run_php("call-sites", SCRIPT) else {
        eprintln!("SKIP: PHP 8.5 is not available");
        return;
    };
    assert!(expected.len() > 60, "PHP printed {expected:?}");
    let dir = std::env::temp_dir().join(format!("phera-call-sites-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("test directory");
    let script = dir.join("index.php");
    std::fs::write(&script, SCRIPT).expect("script");
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    let _ = std::fs::remove_dir_all(&dir);
    let output = String::from_utf8_lossy(&result.output);
    let got: Vec<&str> = output.lines().collect();
    assert_eq!(got, expected.iter().map(String::as_str).collect::<Vec<_>>());
}
