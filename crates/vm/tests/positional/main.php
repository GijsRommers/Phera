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
