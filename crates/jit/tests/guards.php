<?php
declare(strict_types=1);

final class Point {
    public function __construct(public int $x) {}
    public function step(int $i): int { return $i + 2; }
    public function x(): int { return $this->x; }
    public function offset(int $i): int { return ($this->x + $i) * 3; }
}
function plus(int $i): int { return $i + 3; }
function direct(int $i): int { return plus($i); }
function shifted(Point $p, int $i): int { return $p->step($i); }
function getter(Point $p): int { return $p->x(); }
function stepLoop(Point $p, int $n): int {
    $s = 0;
    for ($i = 0; $i < $n; ++$i) { $s += $p->step($i); }
    return $s;
}
function getterLoop(Point $p, int $n): int {
    $s = 0;
    for ($i = 0; $i < $n; ++$i) { $s += $p->x(); }
    return $s;
}
class Base {
    public int $x = 2;
    public function get(): int { return $this->x; }
    public function step(int $i): int { return $i + 1; }
}
class Child extends Base {
    public function get(): int { echo 'override '; return 99; }
    public function step(int $i): int { return $i * 3; }
}
class Hook {
    public int $x { get { echo 'hook '; return 11; } }
}
class Missing {
    public function __get($key) { echo "magic $key "; return 15; }
}
function readSlot($o) { return $o->x; }
function callGet(Base $o) { return $o->get(); }
function callStep(Base $o, int $i) { return $o->step($i); }

$p = new Point(2);
$b = new Base;
// Warm each site independently, including classes that the next calls override.
for ($i = 0; $i < 40; ++$i) echo direct($i), "\n";
for ($i = 0; $i < 40; ++$i) echo shifted($p, $i), "\n";
for ($i = 0; $i < 40; ++$i) echo $p->offset($i), "\n";
for ($i = 0; $i < 40; ++$i) echo stepLoop($p, 128), "\n";
for ($i = 0; $i < 40; ++$i) {
    $p->x = $i;
    echo getter($p), "\n";
}
for ($i = 0; $i < 40; ++$i) {
    $p->x = $i;
    echo getterLoop($p, 128), "\n";
}
for ($i = 0; $i < 40; ++$i) echo readSlot($b), "\n";
for ($i = 0; $i < 40; ++$i) echo callGet($b), "\n";
for ($i = 0; $i < 40; ++$i) echo callStep($b, $i), "\n";
$c = new Child;
echo callGet($c), ' ', callStep($c, 12), "\n";
echo readSlot(new Hook), ' ', readSlot(new Missing), "\n";
$ref =& $b->x;
$ref = 26;
echo readSlot($b), ' ', callGet($b), "\n";
unset($b->x);
try { echo readSlot($b); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { echo callGet($b); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { echo shifted($p, PHP_INT_MAX); }
catch (TypeError $e) { echo $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n"; }
