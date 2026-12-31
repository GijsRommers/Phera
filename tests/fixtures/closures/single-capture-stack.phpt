--TEST--
Nested single captures preserve their receiver and cloned reference captures stay shared
--FILE--
<?php
class Factory {
    private int $offset = 10;
    function make() {
        return fn($y) => fn($z) => $this->offset + $y + $z;
    }
}
$outer = (new Factory)->make();
$a = $outer(1);
$b = $outer(2);
echo $a(3), " ", $b(3), "\n";
$x = 4;
$inc = function () use (&$x) { return ++$x; };
$copy = clone $inc;
echo $inc(), " ", $copy(), " ", $x, "\n";
?>
--EXPECT--
14 15
5 6 6
