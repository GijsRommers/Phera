<?php
// Property and method sites that enter a magic method, for a class that each request declares in its own way.
namespace App;

class Bag
{
    protected array $data = ['name' => 'known'];
    public function __get($n) { return $this->data[$n] ?? "no $n"; }
    public function __set($n, $v) { $this->data[$n] = $v; }
    public function __isset($n) { return isset($this->data[$n]); }
    public function __unset($n) { unset($this->data[$n]); }
    public function __call($n, $a) { return "known $n " . \implode(',', $a); }
    public static function __callStatic($n, $a) { return static::class . " static $n " . \implode(',', $a); }
}
class Offsets implements \ArrayAccess
{
    protected array $d = ['a' => 1];
    public function offsetExists(mixed $o): bool { return isset($this->d[$o]); }
    public function offsetGet(mixed $o): mixed { return $this->d[$o] ?? 'nothing'; }
    public function offsetSet(mixed $o, mixed $v): void { $this->d[$o ?? 'next'] = $v; }
    public function offsetUnset(mixed $o): void { unset($this->d[$o]); }
}
class Uses
{
    public function properties($x)
    {
        $out = [$x->name, isset($x->name), $x->gone ?? 'none', empty($x->name), isset($x->gone)];
        $x->name = 'set';
        $out[] = $x->name;
        $x->more = [1];
        $out[] = \count((array) $x->more);
        unset($x->name);
        $out[] = isset($x->name);
        return \json_encode($out);
    }
    public function calls($x) { return $x->anything(1, 2) . '|' . $x::other(3) . '|' . $x->secret('s'); }
    public function offsets($x)
    {
        $out = [$x['a'], isset($x['a']), $x['b'] ?? 'none', empty($x['a'])];
        $x['b'] = 2; $x[] = 3;
        $out[] = $x['b'];
        unset($x['a']);
        $out[] = isset($x['a']);
        return \json_encode($out);
    }
}
$uses = new Uses;
$read = function ($x) { return $x->hidden . (isset($x->hidden) ? '+' : '-') . $x->touch('t'); };
\Phera\snapshot();
$n = (int) $_GET['n'];
if ($n === 1) {
    eval('namespace App;
    class Later { private $hidden = "one"; private $all = [];
        public function __get($n) { return "get $n"; } public function __set($n, $v) { $this->all[$n] = $v; }
        public function __isset($n) { return $n === "name"; } public function __unset($n) { $this->all = []; }
        public function __call($n, $a) { return "one $n"; } public static function __callStatic($n, $a) { return "one static $n"; } private function touch($x) { return "touched $x"; } }
    class LaterOffsets implements \ArrayAccess { public function offsetExists($o): bool { return true; } public function offsetGet($o): mixed { return "one $o"; }
        public function offsetSet($o, $v): void { } public function offsetUnset($o): void { } }');
} elseif ($n === 2) {
    eval('namespace App;
    class First {} class Second {}
    #[\AllowDynamicProperties] class Later { public $first; public $name = "declared"; public $gone = "here"; protected $hidden = "two"; public $more;
        public function anything($a, $b) { return "real " . $a . $b; } public static function other($x) { return "real static $x"; } public function __call($n, $a) { return "two $n"; } }
    class LaterOffsets extends \ArrayObject { public function __construct() { parent::__construct(["a" => "native"]); } }');
} elseif ($n === 3) {
    eval('namespace App;
    class Later extends Bag { private $hidden = "three"; public function __get($n) { return "[" . parent::__get($n) . "]"; } public function __call($n, $a) { return "three " . parent::__call($n, $a); } }
    class LaterOffsets extends Offsets { public function offsetGet($o): mixed { return "three " . parent::offsetGet($o); } }');
}
for ($i = 0; $i < 3; $i++) {
    foreach (\class_exists('App\Later', false) ? ['App\Later', Bag::class] : [Bag::class] as $class) {
        echo $uses->properties(new $class), ' ', $uses->calls(new $class), "\n";
        foreach ([$class, Bag::class, Uses::class] as $scope) {
            // The same code with the request's class as its scope.
            try { echo @\Closure::bind($read, null, $scope)(new $class), ' '; } catch (\Error $e) { echo $e->getMessage(), ' '; }
        }
        echo "\n";
    }
    foreach (\class_exists('App\LaterOffsets', false) ? ['App\LaterOffsets', Offsets::class] : [Offsets::class] as $class) {
        echo $uses->offsets(new $class), "\n";
    }
}
