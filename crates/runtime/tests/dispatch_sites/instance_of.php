<?php
namespace N;
interface I {}
interface J extends I {}
trait T {
    function isSelf($o) { return $o instanceof self; }
    function isStatic($o) { return $o instanceof static; }
}
class A implements J { use T; }
class B extends A {
    function isParent($o) { return $o instanceof parent; }
    function isParentUpper($o) { return $o instanceof PARENT; }
    function isSelfUpper($o) { return $o instanceof SELF; }
}
class C { use T; }
spl_autoload_register(function ($c) { echo "autoload $c\n"; });
class_alias(A::class, 'N\AA');
$a = new A; $b = new B; $c = new C; $s = 'str'; $n = null;
for ($i = 0; $i < 3; $i++) {
    var_dump($b instanceof A, $a instanceof B, $b instanceof I, $b instanceof J, $c instanceof I);
    var_dump($b instanceof \Missing, $b instanceof Missing2, $s instanceof A, $n instanceof Missing3);
    var_dump($b instanceof AA, $a instanceof AA, $c instanceof AA);
    var_dump($b->isSelf($a), $b->isSelf($b), $a->isSelf($b), $c->isSelf($a), $c->isSelf($c));
    var_dump($b->isStatic($a), $a->isStatic($b), $b->isStatic($b), $c->isStatic($c));
    var_dump($b->isParent($a), $b->isParent($c), $b->isParentUpper($b), $b->isSelfUpper($a), $b->isSelfUpper($b));
    if ($b instanceof I) { echo "branch I\n"; }
    if (!($c instanceof I)) { echo "branch not I\n"; }
    if ($s instanceof A) { echo "never\n"; }
}
$f = function ($o) { return $o instanceof self; };
try { var_dump($f($a)); } catch (\Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { var_dump($f('x')); } catch (\Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$g = \Closure::bind(function ($o) { return $o instanceof static; }, $b, B::class);
var_dump($g($b), $g($a));
