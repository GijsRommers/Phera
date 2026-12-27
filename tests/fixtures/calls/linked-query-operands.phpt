--TEST--
Linked class queries keep namespace bindings, autoload misses and live argument values
--FILE--
<?php
namespace Dispatch;
trait Marker {}
class Subject {
    use Marker;
    private function hidden() {}
    function has(&$name) { return (int) method_exists($this, $name); }
    function traits() { return class_uses(self::class); }
    function other($name) { return method_exists($this, $name); }
}
$s = new Subject;
$name = 'HIDDEN';
echo $s->has($name), "\n";
$traits = $s->traits();
unset($traits[Marker::class]);
if ($s) {
    function method_exists($object, $method) { return 'local'; }
}
echo $s->other('hidden'), "\n";
foreach (['HiDdEn', 'missing', 'traits'] as $name) {
    echo $s->has($name), ' ', implode(',', $s->traits()), "\n";
}
spl_autoload_register(function ($name) {
    echo "loading $name\n";
    class Later { use Marker; }
});
function later() { return class_uses(Later::class); }
echo implode(',', later()), "\n";
echo implode(',', later()), "\n";
?>
--EXPECT--
1
local
1 Dispatch\Marker
0 Dispatch\Marker
1 Dispatch\Marker
loading Dispatch\Later
Dispatch\Marker
Dispatch\Marker
