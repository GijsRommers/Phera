--TEST--
Typed method arithmetic preserves defaults, overflow, coercion and error frames
--FILE--
<?php
class Arithmetic {
    function reduce(int $a, int $b, int $c = 3, int $d = 1): int {
        return ($a - $b) * $c + $d;
    }
    function add($a, $b) { return $a + $b; }
    function remainder(int $a, int $b): int { return $a % $b; }
    function cast(int $n): float { return $n + 1; }
    function change(&$n) { return $n += 2; }
    function &cell(&$n) { return $n; }
    function bad($a) { return $a + $missing; }
    function optional($a, $b = new stdClass) { return $a + 1; }
}
class More extends Arithmetic {
    function reduce(int $a, int $b, int $c = 4, int $d = 2): int {
        return ($a + $b) * $c - $d;
    }
}
function attempt($m, $x, $y) {
    try {
        echo $m->reduce($x, $y), " ", $m->reduce($x, $y, 2), " ",
            $m->reduce($x, $y, 5, 6), "\n";
    } catch (TypeError $e) { echo $e->getTrace()[0]['function'], ": type\n"; }
}
$m = new Arithmetic;
$n = new More;
foreach ([$m, $m, $n, $n, $m] as $v) attempt($v, 7, 2);
attempt($m, "8", "3");
attempt($m, [], 4);
foreach ([4, 4, PHP_INT_MAX, "3", 1.5, 5] as $value) {
    $z = $m->add($value, 1);
    echo get_debug_type($z), " ", (int)($z > 0), "\n";
}
foreach ([3, 5, 0, -1, 4] as $divisor) {
    try { echo $m->remainder(PHP_INT_MIN, $divisor), "\n"; }
    catch (DivisionByZeroError $e) { echo $e->getTrace()[0]['function'], ": zero\n"; }
}
set_error_handler(function ($level, $msg) { echo $msg, "\n"; });
for ($i=0; $i<3; ++$i) {
    $x=3; $ref =& $x; $back =& $m->cell($ref);
    $back++;
    echo $m->change($x), " ", $ref, " ", get_debug_type($m->cast($ref)), "\n";
    echo $m->bad($x), " ", $m->optional($x), "\n";
}
restore_error_handler();
--EXPECT--
16 11 31
16 11 31
34 16 39
34 16 39
16 11 31
16 11 31
reduce: type
int 1
int 1
float 1
int 1
float 1
int 1
-2
-3
remainder: zero
0
0
6 6 float
Undefined variable $missing
6 7
6 6 float
Undefined variable $missing
6 7
6 6 float
Undefined variable $missing
6 7
