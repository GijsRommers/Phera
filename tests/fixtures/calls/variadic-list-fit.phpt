--TEST--
Variadic class and scalar arguments retain PHP value semantics on exact fits and conversions
--FILE--
<?php
declare(strict_types=1);
interface Item {}
class Entry implements Item {
    function __construct(public string $value) {}
    function __destruct() { echo "drop $this->value\n"; }
}
function inspect(Item ...$items) {
    $items[0]->value .= '!';
    echo current($items)->value, ':', func_num_args(), ':', implode(',', array_keys($items)), "\n";
    $items = [];
    foreach (func_get_args() as $item) echo $item->value;
    echo "\n";
}
function wide(float ...$xs) { $xs[] = 1; echo gettype($xs[0]), ':', count($xs), "\n"; }
function write(int &...$xs) { foreach ($xs as &$x) ++$x; }
function make() { echo "make\n"; return new Entry("C"); }
function run() {
    $a = new Entry("A");
    $b = new Entry("B");
    $items = [$a,$b];
    inspect(...$items);
    next($items);
    inspect(...$items);
    echo current($items)->value, "\n";
    inspect($a, $b, make());
    inspect($a, last:$b);
    try { inspect($a, new stdClass, make()); }
    catch (TypeError $e) { echo explode(", called in", $e->getMessage())[0], "\n"; }
    $numbers = [1,2];
    wide(...$numbers);
    write(...$numbers);
    echo implode(',', $numbers), "\n";
    $v = 4;
    $refs = [&$v, 3];
    wide(...$refs);
    write(...$refs);
    echo $v, ':', implode(',', $refs), "\n";
}
run();
?>
--EXPECT--
A!:2:0,1
A!B
A!!:2:0,1
A!!B
B
make
A!!!:3:0,1,2
A!!!BC
drop C
A!!!!:1:0,last
A!!!!
make
inspect(): Argument #2 must be of type Item, stdClass given
double:3
2,3
double:3
5:5,4
drop B
drop A!!!!
drop C
