--TEST--
Closing a suspended delegate runs finally blocks and releases captured objects in order
--FILE--
<?php
class Held {
    function __destruct() { echo "drop\n"; }
}
function items($held) {
    try {
        yield from [7 => 'a', 'b' => 'c'];
        yield from new ArrayIterator([9 => 'd']);
        for ($i = 5; $i > 0; $i--) yield $i;
    } finally {
        echo "close $i\n";
    }
}
function relay($source) {
    try { yield from $source; }
    finally { echo "relay\n"; }
}
$g = relay(items(new Held));
foreach ($g as $k => $v) {
    echo "$k=$v\n";
    if ($v === 3) break;
}
unset($g);
echo "released\n";

function heldOpen() {
    try { yield 'active'; }
    finally { echo "collected\n"; }
}
$owner = new stdClass;
$owner->cycle = $owner;
$owner->generator = heldOpen();
echo $owner->generator->current(), "\n";
unset($owner);
echo "before GC\n";
gc_collect_cycles();
echo "after GC\n";
--EXPECT--
7=a
b=c
9=d
0=5
1=4
2=3
relay
close 3
drop
released
active
before GC
collected
after GC
