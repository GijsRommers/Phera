--TEST--
SplObjectStorage preserves handle order through removal, reinsertion and cloning
--FILE--
<?php
$storage = new SplObjectStorage;
$a = new stdClass;
$b = new stdClass;
$c = new stdClass;
$storage[$a] = null;
$storage[$b] = 'b';
$storage[$c] = 'c';
var_dump(isset($storage[$a]), $storage[$a]);
// Removing a middle entry leaves nonconsecutive handles in insertion order.
unset($storage[$b]);
$storage[$b] = 'reinserted';
$storage[$c] = 'updated';
foreach ($storage as $key => $object) {
    echo $key, ': ', $storage[$object] ?? 'null', ': ', $storage->getInfo() ?? 'null', "\n";
}
$copy = clone $storage;
unset($storage[$a], $storage[$b], $storage[$c]);
$storage[$c] = 'new first';
$storage[$a] = 'out of order';
var_dump(count($copy), $copy[$b], count($storage), $storage[$c], $storage[$a]);
--EXPECT--
bool(true)
NULL
0: null: null
1: updated: updated
2: reinserted: reinserted
int(3)
string(10) "reinserted"
int(2)
string(9) "new first"
string(12) "out of order"
