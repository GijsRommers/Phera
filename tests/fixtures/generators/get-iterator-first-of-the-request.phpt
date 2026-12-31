--TEST--
The first generator of a request is a getIterator() that yields
--FILE--
<?php
class Rows implements IteratorAggregate {
    function __construct(public $rows) {}
    function getIterator(): Generator { foreach ($this->rows as $k => $v) yield $k => $v; }
    function __destruct() { echo "gone\n"; }
}
function walk() { foreach (new Rows(['a' => 1, 'b' => 2]) as $k => $v) echo "$k=$v "; }
walk();
walk();
// The loop holds the object until the first yield, and no longer.
class Lazy implements IteratorAggregate {
    function __construct(public $make) { $GLOBALS['weak'] = WeakReference::create($this); }
    function getIterator(): Traversable { return ($this->make)(); }
}
$held = fn() => $GLOBALS['weak']->get() ? 'held ' : 'gone ';
foreach (new Lazy(function () use ($held) { echo $held(); yield 1; echo $held(); yield 2; }) as $v) echo $v, ' ', $held();
--EXPECT--
a=1 b=2 gone
a=1 b=2 gone
held 1 gone gone 2 gone 
