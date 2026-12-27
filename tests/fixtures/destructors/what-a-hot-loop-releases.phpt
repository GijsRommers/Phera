--TEST--
what-a-hot-loop-releases
--FILE--
<?php
class D {
    function __construct(public $n) {}
    function __destruct() {
        $at = debug_backtrace()[0]; $by = debug_backtrace()[1]['function'] ?? 'main';
        echo "~{$this->n} line {$at['line']} in $by, next id ", spl_object_id(new stdClass), "\n";
    }
}
class Point { function __construct(public int $x, public ?string $name = null) {} function sum(int $n): int { return $this->x + $n; } }
class Node { public $left; public $right; public $value; }
class Box { public $held; public array $list = []; function put($v) { $this->held = $v; } function own($v) { $mine = new Point($v); return $mine->sum(1); } function me() { return $this; } }
class Thrower { function __construct(public $n) {} function __destruct() { throw new Exception("from {$this->n}"); } }

// Objects with only scalars: nothing to run.
function points(int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $p = new Point($i % 10, "p"); $s += $p->sum(2); } return $s; }
// The value that goes holds one with a destructor, every so often, at any depth.
function nested(int $n) {
    for ($i = 0; $i < $n; $i++) {
        $node = new Node; $node->left = new Point($i); $node->right = [[$i], new Node];
        if ($i % 500 == 499) { $node->right[1]->value = new D("nested $i"); }
        $old = $node;
        $node = null;
        $old = $i;
        if ($i % 500 == 499) { echo "after nested $i\n"; }
    }
}
// Lists longer than what Tier 2 looks at, with the destructor at the end.
function long_lists(int $n, int $size) {
    $rows = null;
    for ($i = 0; $i < $n; $i++) {
        $rows = [];
        for ($j = 0; $j < $size; $j++) { $rows[] = $j; }
        if ($i % 4 == 3) { $rows[] = new D("long $i"); $rows[] = 1; }
        $rows = null;
        if ($i % 4 == 3) { echo "after long $i\n"; }
    }
}
// Many values with another owner, and one destructor object with two in the list.
function shared_rows(int $n, int $size) {
    $keep = [];
    for ($j = 0; $j < $size; $j++) { $keep[] = [$j, [$j]]; }
    for ($i = 0; $i < $n; $i++) {
        $copy = [];
        for ($j = 0; $j < $size; $j++) { $copy[] = $keep[$j]; }
        $twice = $i % 20 == 19 ? new D("twice $i") : new Point($i);
        $copy[] = $twice; $copy[] = [$twice];
        $twice = null;
        if ($i % 20 == 19) { echo "two owners left\n"; }
        $copy = null;
        if ($i % 20 == 19) { echo "none left\n"; }
    }
    return count($keep);
}
// A tree with more nodes than Tier 2 looks at.
function tree(int $depth, $leaf) { $n = new Node; if ($depth == 0) { $n->value = $leaf; return $n; } $n->left = tree($depth - 1, null); $n->right = tree($depth - 1, $leaf); return $n; }
// A return gives up locals, the argument and `$this`, in PHP's order.
function gives_up($argument, $number) { $first = new D("first $number"); $list = [new D("in list $number"), $first]; $last = new Box; $last->held = new D("held $number"); return $number; }
function returns(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += points(1); if ($i % 300 == 299) { $s += gives_up(new D("argument $i"), $i); echo "returned $i\n"; } } return $s; }
function chains(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $box = new Box; if ($i % 300 == 299) { $box->held = new D("chain $i"); } $s += $box->me()->own($i % 7); } return $s; }
function result_replaces(int $n) {
    $kept = null;
    for ($i = 0; $i < $n; $i++) { $kept = made($i); if ($i % 300 == 1) { echo "replaced\n"; } }
}
function made(int $i) { if ($i % 300 == 0) { return new D("made $i"); } return $i; }
// Elements and properties.
function writes(int $n) {
    $box = new Box; $list = [0, 0];
    for ($i = 0; $i < $n; $i++) {
        $value = $i % 250 == 0 ? [new D("written $i")] : new Point($i);
        $list[$i & 1] = $value; $box->put($value); $box->list[0] = $value; $value = null;
        if ($i % 250 == 1) { echo "still in the list\n"; }
        if ($i % 250 == 2) { echo "gone\n"; }
    }
}
// Undeclared properties, and a value that a WeakMap keeps on its key.
#[AllowDynamicProperties] class Open {}
function undeclared(int $n, WeakMap $map) {
    for ($i = 0; $i < $n; $i++) {
        $o = new Open; $o->a = $i; $o->b = $i % 400 == 399 ? new D("undeclared $i") : 'text';
        $key = new Point($i);
        if ($i % 400 == 399) { $map[$key] = new D("on a key $i"); }
        $o = null; if ($i % 400 == 399) { echo "object gone\n"; }
        $key = null; if ($i % 400 == 399) { echo "key gone\n"; }
    }
}
function throwing(int $n) {
    $caught = 0;
    for ($i = 0; $i < $n; $i++) {
        try { $v = [$i % 200 == 0 ? new Thrower($i) : new Point($i), 1]; $v = $i; $caught += 0; }
        catch (Exception $e) { echo $e->getMessage(), " line ", $e->getLine(), " v is ", gettype($v), "\n"; $caught++; }
    }
    return $caught;
}
function rows($n) { try { yield $n; yield 2; } finally { echo "finally $n\n"; } }
function generators(int $n) {
    for ($i = 0; $i < $n; $i++) { $held = [$i]; if ($i % 300 == 299) { $held[] = $g = rows($i); $g->current(); $g = null; } $held = null; if ($i % 300 == 299) { echo "after it\n"; } }
}
$guard = new D("guard");
echo points(3000), "\n";
nested(1500);
long_lists(12, 300);
long_lists(12, 100);
echo shared_rows(60, 50), shared_rows(60, 10), "\n";
for ($i = 0; $i < 6; $i++) { $t = tree(9, $i % 3 == 2 ? new D("leaf $i") : $i); $t = null; echo "tree $i\n"; }
echo returns(900), "\n", chains(900), "\n";
result_replaces(900);
writes(1000);
undeclared(1200, new WeakMap);
echo throwing(1000), "\n";
generators(900);
$ids = []; for ($i = 0; $i < 300; $i++) { $a = new Point($i); $b = new Node; $b->left = $a; $a = null; $b = new Point(1); $ids[spl_object_id($b)] = 1; }
echo implode(',', array_keys($ids)), "\n";
$guard = null;
echo points(3000), "\nend\n";
--EXPECT--
19500
~nested 499 line 23 in nested, next id 4
after nested 499
~nested 999 line 23 in nested, next id 5
after nested 999
~nested 1499 line 23 in nested, next id 4
after nested 1499
~long 3 line 34 in long_lists, next id 2
after long 3
~long 7 line 34 in long_lists, next id 2
after long 7
~long 11 line 34 in long_lists, next id 2
after long 11
~long 3 line 34 in long_lists, next id 2
after long 3
~long 7 line 34 in long_lists, next id 2
after long 7
~long 11 line 34 in long_lists, next id 2
after long 11
two owners left
~twice 19 line 49 in shared_rows, next id 2
none left
two owners left
~twice 39 line 49 in shared_rows, next id 2
none left
two owners left
~twice 59 line 49 in shared_rows, next id 2
none left
50two owners left
~twice 19 line 49 in shared_rows, next id 2
none left
two owners left
~twice 39 line 49 in shared_rows, next id 2
none left
two owners left
~twice 59 line 49 in shared_rows, next id 2
none left
10
tree 0
tree 1
~leaf 2 line 104 in main, next id 1024
tree 2
tree 3
tree 4
~leaf 5 line 104 in main, next id 13
tree 5
~argument 299 line 58 in returns, next id 8
~in list 299 line 58 in returns, next id 515
~first 299 line 58 in returns, next id 4
~held 299 line 58 in returns, next id 5
returned 299
~argument 599 line 58 in returns, next id 8
~in list 599 line 58 in returns, next id 6
~first 599 line 58 in returns, next id 5
~held 599 line 58 in returns, next id 7
returned 599
~argument 899 line 58 in returns, next id 8
~in list 899 line 58 in returns, next id 4
~first 899 line 58 in returns, next id 7
~held 899 line 58 in returns, next id 515
returned 899
3597
~chain 299 line 59 in chains, next id 7
~chain 599 line 59 in chains, next id 7
~chain 899 line 105 in main, next id 515
3594
~made 0 line 62 in result_replaces, next id 5
replaced
~made 300 line 62 in result_replaces, next id 5
replaced
~made 600 line 62 in result_replaces, next id 5
replaced
still in the list
~written 0 line 70 in writes, next id 4
gone
still in the list
~written 250 line 70 in writes, next id 4
gone
still in the list
~written 500 line 70 in writes, next id 4
gone
still in the list
~written 750 line 70 in writes, next id 4
gone
~undeclared 399 line 82 in undeclared, next id 8
object gone
~on a key 399 line 83 in undeclared, next id 6
key gone
~undeclared 799 line 82 in undeclared, next id 8
object gone
~on a key 799 line 83 in undeclared, next id 4
key gone
~undeclared 1199 line 82 in undeclared, next id 8
object gone
~on a key 1199 line 83 in undeclared, next id 7
key gone
from 0 line 12 v is integer
from 200 line 12 v is integer
from 400 line 12 v is integer
from 600 line 12 v is integer
from 800 line 12 v is integer
5
finally 299
after it
finally 599
after it
finally 899
after it
5
~guard line 113 in main, next id 515
19500
end
