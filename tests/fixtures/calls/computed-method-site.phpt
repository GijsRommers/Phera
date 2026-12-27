--TEST--
Repeated dynamic calls check the method spelling, receiver class and rebound scope
--FILE--
<?php
class Root {
    private function hidden() { return "root"; }
    public function describe() { return "Root"; }
    public function __call($method, $args) { return "magic:$method"; }
    public function caller() {
        return function ($object, $method) { return $object->$method(); };
    }
}
class Child extends Root {
    private function hidden() { return "child"; }
    public function describe() { return "Child"; }
    public function update(&$n) { return ++$n; }
    public static function kind() { return static::class; }
}
function invoke($object, $name, &$argument) {
    return $object->$name($argument);
}
$a = new Child;
$b = new Root;
$n = 0;
foreach (['UPDATE', 'UPDATE', 'describe', 'DESCRIBE', 'kind', 'MiSs', 'miss', 'UPDATE'] as $name) {
    echo invoke($a, $name, $n), "\n";
}
echo $n, "\n";
foreach ([$a, $b, $a, $b] as $object) echo invoke($object, 'DESCRIBE', $n), "\n";
$call = $a->caller();
foreach ([Root::class, Child::class, null, Root::class] as $scope) {
    $rebound = $call->bindTo($a, $scope);
    echo $rebound($a, 'hidden'), "\n";
}
$name = strtolower('UPDATE');
echo invoke($a, $name, $n), "\n";
?>
--EXPECT--
1
2
Child
Child
Child
magic:MiSs
magic:miss
3
3
Child
Root
Child
Root
root
child
magic:hidden
root
4
