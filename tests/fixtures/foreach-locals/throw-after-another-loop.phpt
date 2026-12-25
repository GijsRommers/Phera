--TEST--
A throw caught in a loop leaves the loop running, whichever loops ran before it
--FILE--
<?php
function thrower() { throw new LogicException('t'); }
function gen() { try { yield 1; } finally { echo 'f '; } }
function generator() {
    foreach ($undefined as &$y) { }
    $x = [1, 2, 3];
    foreach ($x as &$v) {
        $g = gen();
        $g->current();
        try { $g->throw(new LogicException('1')); } catch (LogicException $z) { echo 'c '; }
    }
    echo "\n";
}
generator();

function by_reference($first) {
    foreach ($first as &$y) { echo 'body '; }
    unset($y);
    $x = [1, 2, 3];
    foreach ($x as &$v) {
        try { thrower(); } catch (LogicException $z) { echo "c$v "; }
    }
    echo "\n";
}
function by_value($first) {
    foreach ($first as $y) { echo 'body '; }
    $x = [1, 2, 3];
    foreach ($x as $v) {
        try { thrower(); } catch (LogicException $z) { echo "c$v "; }
    }
    echo "\n";
}
function nested($first) {
    foreach ([1, 2] as $outer) {
        foreach ($first as &$y) { echo 'in '; }
        unset($y);
        $x = [1, 2];
        foreach ($x as &$v) {
            try { thrower(); } catch (LogicException $z) { echo "c$outer$v "; } finally { echo 'fin '; }
        }
        unset($v);
    }
    echo "\n";
}
function thrown_out_of_loops($first) {
    $l = [1, 2];
    foreach ($l as &$o) {
        try {
            foreach ($first as &$y) { thrower(); }
            foreach ($l as $w) {
                foreach ($first as &$yy) { }
                thrower();
            }
        } catch (LogicException) { echo "m$o "; }
    }
    echo "\n";
}
foreach ([null, 5, [], [7]] as $first) {
    echo json_encode($first), "\n";
    @by_reference($first);
    @by_value($first);
    @nested($first);
    @thrown_out_of_loops($first);
}
--EXPECTF--

Warning: Undefined variable $undefined in %s on line 5

Warning: foreach() argument must be of type array|object, null given in %s on line 5
f c f c f c 
null
c1 c2 c3 
c1 c2 c3 
c11 fin c12 fin c21 fin c22 fin 
m1 m2 
5
c1 c2 c3 
c1 c2 c3 
c11 fin c12 fin c21 fin c22 fin 
m1 m2 
[]
c1 c2 c3 
c1 c2 c3 
c11 fin c12 fin c21 fin c22 fin 
m1 m2 
[7]
body c1 c2 c3 
body c1 c2 c3 
in c11 fin c12 fin in c21 fin c22 fin 
m1 m2
