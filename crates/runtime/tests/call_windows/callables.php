<?php
// Arguments and results of the type `callable`: each call site runs more
// than once, so the later rounds go through what the first one recorded.
set_error_handler(function ($no, $text, $file, $line) { echo "[$text @$line]\n"; return true; });

function plain($x) { return "plain($x)"; }

abstract class Base {
    public function run($x) { return "Base::run($x)"; }
    public static function make($x) { return static::class . "::make($x)"; }
    private function hidden($x) { return "Base::hidden($x)"; }
    protected function guarded($x) { return "Base::guarded($x)"; }
    abstract public function todo($x);
    abstract public static function never($x);
    public function own(): callable { $f = [$this, 'hidden']; return $f; }
    public function takeOwn() { return $this->take([$this, 'hidden']); }
    public function takeGuarded() { return $this->take([$this, 'guarded']); }
    private function take(callable $f) { $g = $f; return $g(0); }
}
class Child extends Base {
    public function run($x) { return "Child::run($x)"; }
    public function hidden($x) { return "Child::hidden($x)"; }
    public function todo($x) { return "todo($x)"; }
    public static function never($x) { return "never($x)"; }
    private function secret($x) { return "secret($x)"; }
    public function __invoke($x) { return "invoke($x)"; }
}
class Magic { public function __call($n, $a) { return "$n!"; } public static function __callStatic($n, $a) { return "$n!!"; } }
trait Shared { public static function help($x) { return "help($x)"; } }

class Taker {
    public $f;
    public function method(callable $f, $x) { $g = $f; return is_array($g) || is_string($g) ? call_user_func($g, $x) : $g($x); }
    public function late(string $s, callable $f, int $x) { $g = $f; return $s . call_user_func($g, $x); }
    public function maybe(?callable $f = null, $x = 1) { $g = $f; return $g ? call_user_func($g, $x) : 'none'; }
    public function either(callable|int $f) { $g = $f; return is_int($g) ? "int $g" : 'callable'; }
    public static function fixed(callable $f, $x) { $g = $f; return call_user_func($g, $x); }
    public function rest(callable ...$f) { $n = 0; foreach ($f as $g) { ++$n; } return $n; }
    public function back($f): callable { $g = $f; return $g; }
    public function maybeBack($f): callable|false { $g = $f; return $g; }
    public function getter(): callable { return $this->f; }
    public function same(callable $f): callable { return $f; }
}
function direct(callable $f, $x) { $g = $f; return call_user_func($g, $x); }

function show($v) {
    if ($v instanceof Closure) { return 'Closure'; }
    if (is_array($v)) { return '[' . (is_object($v[0] ?? null) ? get_class($v[0]) : json_encode($v[0] ?? null)) . ',' . json_encode($v[1] ?? null) . ']'; }
    return is_object($v) ? get_class($v) : var_export($v, true);
}
function attempt(callable $f): void {
    try { echo show($f()), "\n"; }
    catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/, called in .*? on line/', ', called on line', $e->getMessage()), ' @', $e->getLine(), "\n"; }
}

$t = new Taker; $c = new Child; $m = new Magic; $one = 'run';
$cases = [
    'method' => [$c, 'run'], 'other case' => [$c, 'RUN'], 'static on object' => [$c, 'make'], 'class pair' => ['Child', 'make'],
    'lower class' => ['child', 'Make'], 'root class' => ['\Child', 'make'], 'abstract class' => ['Base', 'make'], 'abstract method' => ['Base', 'never'],
    'not static' => ['Child', 'run'], 'overridden private' => [$c, 'hidden'], 'protected' => [$c, 'guarded'], 'private' => [$c, 'secret'], 'missing' => [$c, 'nope'],
    'magic' => [$m, 'any'], 'static magic' => ['Magic', 'any'], 'trait' => ['Shared', 'help'], 'parent' => [$c, 'parent::run'], 'colon' => [$c, 'Base::run'],
    'invoke' => $c, 'invoke pair' => [$c, '__invoke'], 'no invoke' => $t, 'closure' => fn($x) => "closure($x)", 'closure pair' => [fn($x) => "pair($x)", '__invoke'],
    'function' => 'plain', 'native' => 'abs', 'native upper' => 'ABS', 'string method' => 'Child::make', 'unknown function' => 'nope', 'unknown class' => ['Nope', 'x'],
    'native method' => [new ArrayObject([1]), 'offsetExists'], 'three' => [$c, 'run', 1], 'one' => [$c], 'empty' => [], 'keys' => ['a' => $c, 'b' => 'run'], 'swapped' => [1 => 'run', 0 => $c],
    'bad name' => [$c, 5], 'reference' => [$c, &$one], 'null' => null, 'int' => 7, 'false' => false,
];
foreach ($cases as $name => $f) {
    echo "== $name\n";
    foreach ([1, 2] as $round) {
        attempt(function () use ($t, $f, $round) { return $t->method($f, $round); });
        attempt(function () use ($t, $f, $round) { return $t->late('s', $f, $round); });
        attempt(function () use ($t, $f) { return $t->maybe($f); });
        attempt(function () use ($t, $f) { return $t->either($f); });
        attempt(function () use ($f, $round) { return Taker::fixed($f, $round); });
        attempt(function () use ($f, $round) { return direct($f, $round); });
        attempt(function () use ($t, $f) { return $t->rest($f, $f); });
        attempt(function () use ($t, $f) { return $t->back($f); });
        attempt(function () use ($t, $f) { return $t->maybeBack($f); });
        attempt(function () use ($t, $f) { $t->f = $f; return $t->getter(); });
        attempt(function () use ($t, $f) { return $t->same($f); });
    }
}
echo "== scope\n";
foreach ([1, 2] as $round) {
    attempt(fn() => $c->takeOwn());
    attempt(fn() => $c->takeGuarded());
    attempt(fn() => $c->own());
}
echo "== owners\n";
class Loud { function __destruct() { echo "gone\n"; } function hi($x) { return "hi($x)"; } }
foreach ([1, 2] as $round) {
    echo $t->method([new Loud, 'hi'], $round), "\n";
    attempt(fn() => $t->late('s', [new Loud, 'hi'], 'word'));
    $back = $t->back([new Loud, 'hi']);
    $back = null;
    $t->back([new Loud, 'hi']);
    echo "next\n";
}
