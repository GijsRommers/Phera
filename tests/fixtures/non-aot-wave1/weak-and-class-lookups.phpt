--TEST--
WeakMap reads do not retain keys and class queries retain trait and autoload rules
--FILE--
<?php
trait InnerTrait { private function secret() {} }
trait OuterTrait { use InnerTrait; }
class Holder {
    use OuterTrait;
    public function query($map, $name) {
        var_dump($map->offsetExists($this), $map->offsetGet($this), method_exists($this, $name));
        echo count(class_uses(self::class)), "\n";
    }
}
class ChildHolder extends Holder {}
$map = new WeakMap;
$holder = new ChildHolder;
$weak = WeakReference::create($holder);
$map[$holder] = null;
$holder->query($map, 'SeCrEt');
$map[$holder] = 9;
$holder->query($map, 'missing');
var_dump(method_exists(ChildHolder::class, 'secret'), method_exists(Holder::class, 'secret'));
echo implode(',', class_uses(Holder::class)), '/', count(class_uses($holder)), "\n";
unset($holder);
gc_collect_cycles();
var_dump($weak->get(), count($map));
spl_autoload_register(function ($name) {
    echo "load $name\n";
    if ($name === 'AutoHolder') { class AutoHolder { use OuterTrait; } }
});
var_dump(@class_uses('AutoHolder', false));
echo count(class_uses('AutoHolder')), "\n";
var_dump(method_exists('AutoHolder', 'SECRET'));
--EXPECT--
bool(false)
NULL
bool(true)
1
bool(true)
int(9)
bool(false)
1
bool(false)
bool(true)
OuterTrait/0
NULL
int(0)
bool(false)
load AutoHolder
1
bool(true)
