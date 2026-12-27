--TEST--
A bare $this argument keeps the bound receiver, method scope and ordinary call errors
--FILE--
<?php
class ParentKey {
    private static array $groups = [['id' => 7]];
    private function read(int $n): int { return $n + 1; }
    public function __call($method, $args) { echo "$method ", $args[0], "\n"; }
    public function lookup(string $method, string $key) {
        var_dump(method_exists($this, $method));
        return $this->$method(self::$groups[0][$key]);
    }
    public function check($map) {
        var_dump($map->offsetExists($this));
        try { var_dump($map->offsetGet($this)); }
        catch (Error $e) { echo get_class($e), "\n"; }
    }
    public function reader() { return function ($map) { return $map->offsetGet($this); }; }
    public static function unbound($map) { return $map->offsetGet($this); }
}
class ChildKey extends ParentKey {
    public function read($n) { return -1; }
}
class Overridden {
    function offsetExists($key) { echo get_class($key), "\n"; return true; }
    function offsetGet($key) { return 11; }
}
$a = new ChildKey;
$b = new ParentKey;
var_dump($a->lookup('ReAd', 'id'));
$a->lookup('MiSsInG', 'id');
$map = new WeakMap;
$a->check($map);
$map[$a] = null;
$a->check($map);
$map[$a] = 4;
$map[$b] = 9;
$a->check($map);
var_dump($a->reader()->call($b, $map));
$a->check(new Overridden);
try { ParentKey::unbound($map); } catch (Error $e) { echo $e->getMessage(), "\n"; }
?>
--EXPECT--
bool(true)
int(8)
bool(false)
MiSsInG 7
bool(false)
Error
bool(false)
NULL
bool(true)
int(4)
int(9)
ChildKey
bool(true)
int(11)
Using $this when not in object context
