<?php
declare(strict_types=1);

interface Token {}
class Box implements Token {
    const DATA = ['box', false];
    public static function data() { return static::DATA; }
    public function __construct(public $value, public array $map = []) {}
    public function get() { return $this->value; }
    public function same($v) { return $v; }
    public function has($key) { return isset($this->map[$key]); }
    public function chain() { return $this->get()->get(); }
    public function contains($k) { return $this->get()->has($k); }
    public static function pass($v) { return $v; }
    public static function forward($v) { return static::pass($v); }
}
class Alternate extends Box {
    const DATA = ['other', null];
    public function get() { return $this->map; }
    public function same($v) { return false; }
    public function has($key) { return null; }
    public static function pass($v) { return 'alternate'; }
}
class Arithmetic {
    public function same($v) { return $v + 1; }
}
class Throws {
    public function get() { echo "throw once\n"; throw new LogicException('failure'); }
}
class Magic {
    public function __call($method, $args) { echo "magic $method\n"; return $args[0]; }
}
class Hidden {
    private function get() { return 'secret'; }
}
class ByRef {
    public $v = 11;
    public function &get() { return $this->v; }
    public function same(&$v) { $v[] = 'changed'; return $v; }
}
class Checked {
    public function same(string $v): string { return $v; }
    public function get(): string { return false; }
}
class Effect {
    public function __construct(public $id) {}
    public function __destruct() { echo "drop $this->id\n"; }
}
class Hook {
    public string $value { get { echo "hook\n"; return "via-hook"; } }
    public function get() { return $this->value; }
}
function project($o, $v) { return $o->same($v); }
function viaStatic($v) { return Box::pass($v); }
function getter($o) { return $o->get(); }
function hasKey($o, $key) { return $o->has($key); }
function chained($o) { return $o->get()->get(); }
function data() { return Box::DATA; }
function dataOf($o) { return $o::DATA; }
function token($o) { return $o instanceof Token; }
function branchToken($o) { if ($o instanceof Token) return 7; return -1; }
function undefinedKey($o) { return $o->has($missing); }
function observe($fn) {
    try { var_dump($fn()); }
    catch (Throwable $e) {
        echo get_class($e), ' ', $e->getMessage(), "\n";
        foreach (array_slice($e->getTrace(), 0, 2) as $frame) {
            echo $frame['class'] ?? '', $frame['function'], "\n";
        }
    }
}
set_error_handler(function ($level, $message) { echo "$level $message\n"; return true; });
$shared = 'shared';
$a = new Box(null, ['false'=>false, 'null'=>null, 'alias'=>&$shared, 2=>0]);
$b = new Alternate('ignored', [17]);
$outer = new Box($a);
$object = new stdClass;
$values = [str_repeat('x', 80), ['k'=>&$shared], $object, false, true, null, 2.5, 9];
$keys = ['false', 'null', 'missing', 2, '2', 'alias'];
for ($i=0; $i<256; ++$i) {
    $v = $values[$i%8];
    $a->value = $v;
    $outer->value = $o = ($i%3) ? $a : $b;
    $k = $keys[$i%6];
    $out[] = [project($o, $v) === $v, viaStatic($v) === $v, Box::forward($v) === $v,
        Alternate::forward($v), getter($o) === $v, chained($outer) === $v,
        $outer->chain() === $v, hasKey($o, $k), $outer->contains($k),
        token($v), token($o), branchToken($v), branchToken($o), data(), dataOf($o), $o::data()];
}
echo hash('sha256', serialize($out)), "\n";
$array = ['x'=>['k'=>1], 'shared'=>&$shared];
$copy = project($a, $array);
$copy['x']['k'] = 2;
$copy['shared'] = 'updated';
var_dump($array, $shared, project(new ByRef, $array), $array);
$a->value = new Effect('first');
$outer->value = $a;
$hold = chained($outer);
$a->value = null;
echo "still alive\n";
unset($hold);
echo "released\n";
var_dump(project(new Arithmetic, PHP_INT_MAX), project(new Magic, 'argument'));
var_dump(getter(new Hook), getter(new ByRef), undefinedKey($a));
observe(fn() => project(new Checked, 123));
observe(fn() => getter(new Checked));
observe(fn() => getter(new Hidden));
$outer->value = new Throws;
observe(fn() => chained($outer));
$lazy = (new ReflectionClass(Box::class))->newLazyGhost(function ($box) {
    echo "initialize once\n";
    $box->value = viaStatic('initialized');
});
$outer->value = $lazy;
var_dump(chained($outer), chained($outer));
