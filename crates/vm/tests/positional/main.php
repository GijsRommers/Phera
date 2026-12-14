<?php
namespace App;

function known($x) { echo is_null($x), '/', is_string('a'), "\n"; }
known(null);
eval('namespace App; function IS_NULL($x) { return "eval"; }');
include __DIR__.'/late.php';
known(null);
echo is_null(1), '/', is_string(1), "\n";
function is_array($x) { return 'declared'; }
echo is_array([]), "\n";

class A {
    static function name($x) { return static::class . $x; }
    static function via($x) { return self::name($x).'/'.static::name($x); }
    private static function secret() {}
    static function __callStatic($name, $args) { return $name.$args[0]; }
    static function fail($x) { throw new \Exception($x); }
}
class B extends A {
    static function name($x) { return parent::name($x).'!'; }
}
function items() { yield 2; yield 3; }
$x = 4;
for ($i = 0; $i < 3; $i++) {
    echo B::via($i), ' ', B::secret($i), ' ', add($x, $i), "\n";
    echo pair(...[1, 2]), ' ', pair(...items()), ' ', pair(...['b' => 3, 'a' => 4]), "\n";
    $a = [$i, 3];
    add(...$a);
    echo $a[0], "\n";
    try {
        B::fail('x');
    } catch (\Exception $e) {
        echo $e->getLine(), '/', $e->getTrace()[0]['line'], "\n";
    }
    try {
        missing($i);
    } catch (\Error $e) {
        echo $e->getMessage(), "\n";
    }
}

function unpackRow($row) {
    $copy = $row;
    echo pair(...$row[1]), ' ', add(...$row[1]), ' ', $row[1][0], ' ', $copy[1][0], "\n";
    $alias =& $row[1];
    echo pair(...$alias), ' ', add(...$alias), ' ', $row[1][0], ' ', $copy[1][0], "\n";
}
unpackRow([0, [5, 6]]);

spl_autoload_register(function($class) {
    echo 'load ', $class, "\n";
    eval('namespace App; class Late { public static function twice($x) { return $x + $x; } }');
});
for ($i = 0; $i < 3; $i++) echo Late::twice($i), "\n";

class Magic {
    public $stored = 'real';
    function __get($name) { return "missing($name)"; }
    function read($key) { return $this->$key; }
}
$m = new Magic;
foreach (['one', 'stored', 'two'] as $name) echo $m->read($name), "\n";

class Reader {
    function twice(int $value) { return $value * 2; }
    function run($row, $key, $method) { return $this->$method($row[0][$key]); }
}
$r = new Reader;
foreach ([2, '3'] as $value) echo $r->run([['id' => $value]], 'id', 'twice'), "\n";
function branches($first) {
    if ($first) return is_int(1);
    return is_int('second');
}
echo branches(true), "\n";
eval('namespace App; function is_int($x) { return "late"; }');
echo branches(true), '/', branches(false), "\n";

class Box {
    public readonly int $id;
    public int $n = 0;
    public int $twice { set { $this->n = 2 * $value; } }
    public function __construct() { $this->id = 5; }
    public function __set($key, $value) { echo "$key=$value\n"; }
    public function closures(&$n) {
        $copy = $n;
        return [
            function () use ($copy, &$n) { return $this->id + $copy + ++$n; },
            static function () { return isset($this) ? 'bound' : static::class; },
        ];
    }
}
class ChildBox extends Box {}
$box = new ChildBox;
$n = 2;
[$bound, $unbound] = $box->closures($n);
echo $bound(), '/', $n, '/', $unbound(), "\n";
$factorial = function ($n) use (&$factorial) { return $n ? $n * $factorial($n-1) : 1; };
echo $factorial(5), "\n";
$box->twice = 8;
echo $box->n, "\n";
$box->other = 3;
try { $box->id = 7; } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { $box->n = []; } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }

function six(int $a, $b, $c, $d, $e, $f = 6) { return $a+$b+$c+$d+$e+$f; }
function pass(callable $fn, &$n) { return $fn($n, 2, 3, 4, 5, 6); }
function checked($x): int { try { return $x; } finally { echo 'finally/'; } }
eval('declare(strict_types=1); namespace App; function strictChecked($x): int { try { return $x; } finally { echo "strict/"; } }');
for ($i=0; $i<2; $i++) {
    echo six($n,2,3,4,5), '/', six($n,2,3,4,5,7), '/', pass(fn($a,$b,$c,$d,$e,$f) => $a+$f, $n), "\n";
    echo checked('7'), '/', strictChecked(4), "\n";
    try { strictChecked('7'); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
}
class Proxy {
    static function __callStatic($name, $args) { return (new self)->$name(...$args); }
    function __call($name, $args) { return $name . ':' . $args[0] . $args[1]; }
}
echo Proxy::MixedCase($n, $i), "\n";
function install() { eval('namespace App; function is_bool($v) { return "shadow"; }'); return true; }
echo is_bool(install()), '/', is_bool(true), "\n";

class Runner {
    public function __invoke(int $n, int $extra = 5) { return $n + $extra; }
    protected static array|bool $state = false;
    private static function store($value) { static::$state = $value; }
    public static function check($value) {
        $cls = static::class;
        $cls::store($value);
        return static::$state[0];
    }
}
$run = new Runner;
echo $run(3), '/', Runner::check([12]), "\n";
function aliases(&$a, &$b) {
    $x =& $a;
    $x =& $b;
    ++$x;
    $class = Runner::class;
    if ($a instanceof $class) echo $a($x), "\n";
}
aliases($run, $n);
echo $n, "\n";

function staticCopy() {
    static $a;
    $a ??= [1, 2];
    return $a;
}
$copy = staticCopy();
$copy[0] = 9;
echo staticCopy()[0], '/', $copy[0], "\n";
function capturedWarning() {
    set_error_handler(static function ($level, $message) { echo $message, "\n"; });
    $f = function () use ($missing) { return $missing; };
    restore_error_handler();
    echo $f() ?? 'quiet', "\n";
}
capturedWarning();
class Stored {
    public static int $value = 1;
    public static function change($v) { static::$value = $v; }
}
$alias =& Stored::$value;
Stored::change(42);
echo $alias, "\n";
try { Stored::change([]); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }

class ChildRunner extends Runner {}
class HidingRunner extends Runner {
    private static function store($value) {}
}
echo ChildRunner::check([23]), "\n";
try { HidingRunner::check([24]); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
