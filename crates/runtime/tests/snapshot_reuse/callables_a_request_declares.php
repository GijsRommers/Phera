<?php
// Callable values, and calls with named, unpacked and surplus arguments, of code that each request declares in its own way.
namespace App;

class Known
{
    public function __construct(protected string $tag = 'known') {}
    public function run($a = 0, $b = 0) { return "$this->tag run $a$b"; }
    public static function st($a = 0, $b = 0) { return static::class . " st $a$b"; }
    public function __invoke($a = 0, $b = 0) { return "$this->tag invoke $a$b"; }
}
function known($a = 0, $b = 0) { return "known $a$b"; }
class Calls
{
    public function value($f) { return $f(1, 2); }
    public function named($f) { return $f(b: 1, a: 2); }
    public function spread($f, $list) { return $f(...$list); }
    public function forward($f) { return \call_user_func($f, 5, 6) . '/' . \call_user_func_array($f, [7, 8]) . '/' . \call_user_func_array($f, ['b' => 1]); }
    public function closure($f) { return \Closure::fromCallable($f)(3, 4) . '/' . $f(...)(5); }
    public function map($f) { return \implode(',', \array_map($f, [1, 2])); }
    public function direct() { return later(1, 2) . '/' . later(b: 1, a: 2) . '/' . later(...['b' => 3]) . '/' . later(...[1, 2]) . '/' . (later(...))(9) . '/' . later(1, 2, 3); }
    public function method($x) { return $x->run(b: 1, a: 2) . '/' . $x->run(...[1, 2]) . '/' . ($x->run(...))(4) . '/' . $x::st(b: 5) . '/' . ($x::st(...))(6); }
    public function create($class) { return (new $class(tag: 'made'))->run(1, 2); }
}
$calls = new Calls;
$closure = function ($a = 0, $b = 0) { return isset($this) ? $this->tag . ' ' . static::class . " $a$b" : "unbound $a$b"; };
\Phera\snapshot();
$n = (int) $_GET['n'];
if ($n === 1) {
    eval('namespace App; function later($a = 0, $b = 0) { return "one $a$b"; }
    class Later extends Known { public function run($a = 0, $b = 0) { return "one $this->tag $a$b"; } }');
} elseif ($n === 2) {
    eval('namespace App; function between() {} class Between {} function later($b = 0, $a = 0, ...$rest) { return "two $a$b" . \count($rest) . \count(\func_get_args()); }
    class Later { public $tag = "own"; public function __construct($x = 0, $tag = "") { $this->tag = $x . $tag; } public function __call($n, $a) { return "two $n " . \json_encode($a); }
        public static function __callStatic($n, $a) { return "two static $n " . \json_encode($a); } public function __invoke($b = 0, $a = 0) { return "two invoke $a$b"; } }');
} elseif ($n === 3) {
    eval('namespace App; class Later extends Known { public static function st($b = 0, $a = 0, $c = "c") { return "three $a$b$c"; } public function run($b = 0, $a = 0) { return "three $b$a"; } }');
    if (true) { function later(string $a = 'x', string $b = 'y') { return "three $a.$b"; } }
}
$has = $n !== 0;
$values = ['App\known', new Known, [new Known, 'run'], [Known::class, 'st'], Known::class . '::st', known(...), $closure];
if ($has) {
    $later = new Later;
    \array_push($values, 'App\later', $later, [$later, 'run'], ['App\Later', 'st'], 'App\Later::st', later(...), $later->run(...), \Closure::bind($closure, $later, Later::class));
}
for ($i = 0; $i < 3; $i++) {
    foreach ($values as $f) {
        foreach (['value', 'named', 'forward', 'closure', 'map'] as $way) {
            try { echo $calls->$way($f), ' '; } catch (\Error $e) { echo $e->getMessage(), ' '; }
        }
        echo $calls->spread($f, [1, 2]), ' ', $calls->spread($f, ['b' => 1]), "\n";
    }
    try { echo $calls->direct(), "\n"; } catch (\Error $e) { echo $e->getMessage(), "\n"; }
    foreach ($has ? [Later::class, Known::class] : [Known::class] as $class) {
        echo $calls->method(new $class), ' ', $calls->create($class), "\n";
    }
}
