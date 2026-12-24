--TEST--
hot-loops-while-one-is-due
--FILE--
<?php
class D { function __construct(public $n) {} function __destruct() { echo "~{$this->n}\n"; } }
final class Box {
    public $held; public array $list = [];
    function put($value) { $this->held = $value; }
    function swap($value) { $old = $this->held; $this->held = $value; return $old; }
    function same($value) { return $value; }
}
function sum(int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i; } return $s; }
function over_a_variable(array $objects) {
    $last = null;
    foreach ($objects as $i => $_) { $objects[$i] = 0; $last = null; echo "$i,"; }
    echo "\n";
}
function elements(int $n) {
    $list = [];
    for ($i = 0; $i < $n; $i++) { $list[$i] = $i % 500 == 499 ? new D("element $i") : $i; }
    for ($i = 0; $i < $n; $i++) { $list[$i] = 0; if ($i % 500 == 499) { echo "after $i\n"; } }
    for ($i = 0; $i < 3; $i++) { $list[$i] = new D("unset $i"); }
    for ($i = 0; $i < $n; $i++) { unset($list[$i]); if ($i < 3) { echo "unset $i\n"; } }
}
function properties(int $n) {
    $box = new Box;
    for ($i = 0; $i < $n; $i++) {
        $box->put($i % 400 == 0 ? new D("property $i") : $i);
        if ($i % 400 == 1) { echo "over $i\n"; }
        $old = $box->swap($i % 400 == 2 ? [new D("swapped $i")] : null);
        if ($i % 400 == 3) { echo "swap $i\n"; }
        $old = $box->same($old);
        if ($i % 400 == 4) { echo "same $i\n"; }
    }
}
function two_owners(int $n) {
    for ($i = 0; $i < $n; $i++) {
        $a = $i % 600 == 599 ? new D("both $i") : new Box;
        $b = $a; $a = null;
        if ($i % 600 == 599) { echo "one left\n"; }
        $b = null;
        if ($i % 600 == 599) { echo "none left\n"; }
    }
}
function returned(int $n) {
    $make = function ($i) { $first = new D("local $i"); $second = new D("result $i"); return $second; };
    for ($i = 0; $i < $n; $i++) { sum(2); if ($i % 700 == 699) { $kept = $make($i); echo "returned\n"; $kept = null; echo "dropped\n"; } }
}
$guard = new D("guard");
echo sum(3000), "\n";
elements(1500);
properties(1200);
two_owners(1800);
returned(1400);
over_a_variable([new D("a"), new D("b")]);
$guard = null;
echo sum(3000), "\n";
--EXPECT--
4498500
~element 499
after 499
~element 999
after 999
~element 1499
after 1499
~unset 0
unset 0
~unset 1
unset 1
~unset 2
unset 2
over 1
~property 0
~swapped 2
swap 3
same 4
over 401
~property 400
~swapped 402
swap 403
same 404
over 801
~property 800
~swapped 802
swap 803
same 804
one left
~both 599
none left
one left
~both 1199
none left
one left
~both 1799
none left
~local 699
returned
~result 699
dropped
~local 1399
returned
~result 1399
dropped
0,1,~a

~b
~guard
4498500
