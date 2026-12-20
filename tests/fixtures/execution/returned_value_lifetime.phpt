--TEST--
Returning mixed values into a reused local preserves aliases, array copies and destructor order
--FILE--
<?php
class Returned {
    function __construct(private string $id) {}
    function __destruct() { echo "drop $this->id\n"; }
}
class Forward {
    function value($v) { return $v; }
}
function cycleReturns($forward, $byRef) {
    $old = new Returned("initial");
    if ($byRef) $alias =& $old;
    $items = ["original"];
    for ($i = 0; $i < 9; ++$i) {
        $old = $forward->value(match ($i) {
            0, 1 => $i,
            2 => PHP_INT_MAX,
            3 => str_repeat("x", 4),
            4 => $items,
            5 => new Returned("middle"),
            6 => 1.25,
            7 => false,
            8 => null,
        });
        if ($byRef && $old !== $alias) echo "broken alias\n";
        if (is_array($old)) $old[0] = "copy";
        echo get_debug_type($old), " ", json_encode($old), "\n";
    }
    echo $items[0], "\n";
}
cycleReturns(new Forward, false);
cycleReturns(new Forward, true);
--EXPECT--
drop initial
int 0
int 1
int 9223372036854775807
string "xxxx"
array ["copy"]
Returned {}
drop middle
float 1.25
bool false
null null
original
drop initial
int 0
int 1
int 9223372036854775807
string "xxxx"
array ["copy"]
Returned {}
drop middle
float 1.25
bool false
null null
original
