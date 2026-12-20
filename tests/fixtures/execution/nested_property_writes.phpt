--TEST--
Direct and forwarded property writes honor PHP scope, references, hooks, overflow and traces
--FILE--
<?php
declare(strict_types=1);

class Counter {
    private int $n = 0;
    function change(int $d): void { $this->n += $d; }
    function changeThrough(int $d): void { $this->change($d); }
    function set(int $d): void { $this->n = $d; }
    function setThrough(int $d): void { $this->set($d); }
    function scale(int $d) { $this->n *= $d; }
    function decrease(int $d) { $this->n -= $d; }
    function get(): int { return $this->n; }
    function &alias() { return $this->n; }
}
class Twice extends Counter {
    public int $n = 9;
    function change(int $d): void { parent::change(2 * $d); }
}
function apply($obj, $by) { $obj->changeThrough($by); }
function setValue($obj, $n) { return $obj->setThrough($n); }

$c = new Counter;
$t = new Twice;
for ($i = 0; $i < 6; ++$i) apply($i % 2 ? $t : $c, 3);
echo $c->get(), " ", $t->get(), " ", $t->n, "\n";
for ($i = 1; $i <= 3; ++$i) {
    var_dump(setValue($c, $i));
    $c->scale($i);
    $c->decrease(1);
    echo $c->get(), "\n";
}
$n =& $c->alias();
apply($c, 2);
echo $n, "\n";
setValue($c, 100);
echo $n, "\n";

$w = new Counter;
foreach ([1, 2, PHP_INT_MAX, 3, '4'] as $d) {
    try {
        $w->changeThrough($d);
    } catch (TypeError $e) {
        echo implode(',', array_column($e->getTrace(), 'function')), "\n";
    }
    echo $w->get(), "\n";
}
class Hooked {
    public int $n = 0 { set => max(0, $value); }
    function set(int $n): void { $this->n = $n; }
    function via(int $n): void { $this->set($n); }
}
class Frozen {
    function __construct(public readonly int $n) {}
    function set(int $n): void { $this->n = $n; }
    function via(int $n): void { $this->set($n); }
}
class VirtualNumber {
    function __set($name, $value) { echo "$name=$value\n"; }
    function set(int $n): void { $this->n = $n; }
    function via(int $n): void { $this->set($n); }
}
$h = new Hooked;
$f = new Frozen(7);
$v = new VirtualNumber;
for ($i = 1; $i <= 3; ++$i) {
    $h->via(-$i);
    $v->via($i);
    try { $f->via($i); }
    catch (Error $e) { echo $e->getMessage(), "\n"; }
}
echo $h->n, " ", $f->n, "\n";
--EXPECT--
9 18 9
NULL
0
NULL
3
NULL
8
10
100
1
3
change,changeThrough
3
6
changeThrough
6
n=1
Cannot modify readonly property Frozen::$n
n=2
Cannot modify readonly property Frozen::$n
n=3
Cannot modify readonly property Frozen::$n
0 7
