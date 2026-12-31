--TEST--
Reflected method handles keep their declaration across private methods, overrides and named arguments
--FILE--
<?php
class BaseService {
    private function hidden() { return 'hidden'; }
    public function adjust(int $x, int $by = 3): int { return $x + $by; }
    public function receive(BaseService $s, int ...$more): ?string { return null; }
    public function change(&$value) { ++$value; }
    public function source() { return debug_backtrace()[1]['function']; }
}
class SubService extends BaseService {}
class OverrideService extends SubService {
    public function adjust(int $x, int $by = 3): int { return -1; }
}
$r = new ReflectionClass(SubService::class);
$object = new OverrideService;
for ($i = 0; $i < 2; ++$i) {
    $named = new ReflectionMethod(SubService::class, 'ADJUST');
    var_dump($named->invoke($object, 4));
    foreach ($r->getMethods() as $m) {
        echo $m->name, " ";
        switch ($m->name) {
        case 'adjust': var_dump($m->invokeArgs($object, ['by' => 5, 'x' => 8])); break;
        case 'receive': var_dump($m->invoke($object, $object)); break;
        case 'change': $x = 0; $m->invokeArgs($object, [&$x]); var_dump($x); break;
        case 'source': echo $m->invoke($object), "\n"; break;
        }
    }
    try { $named->invokeArgs($object, [1, 'x' => 2]); }
    catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { $named->invoke(new stdClass, 1); }
    catch (ReflectionException $e) { echo "wrong receiver\n"; }
}
?>
--EXPECT--
int(7)
adjust int(13)
receive NULL
change int(1)
source invoke
Named parameter $x overwrites previous argument
wrong receiver
int(7)
adjust int(13)
receive NULL
change int(1)
source invoke
Named parameter $x overwrites previous argument
wrong receiver
