--TEST--
Repeated generator resumes stop at the current operation on a type error, throw or receiver change
--FILE--
<?php
function collect($n) {
    $out = 0;
    for ($i = 0; $i < $n; ++$i) $out += yield $i;
    return $out;
}
function drive($g, $end) {
    $g->rewind();
    for ($i = 1; $i <= $end; ++$i) $g->send($i);
}
function relay($items) { return yield from $items; }
$source = collect(100005);
$g = relay($source);
drive($g, 100000);
echo $g->key(), ' ', $source->current(), "\n";
try { $g->rewind(); }
catch (Exception $e) { echo $e->getMessage(), "\n"; }
try { $g->throw(new RuntimeException("aborted")); }
catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
var_dump($source->valid(), $g->valid());

$g = collect(4);
drive($g, 6);
echo $g->getReturn(), "\n";

// Fall back after the producer has already added the sent value.
$g = collect('4');
drive($g, 4);
echo $g->getReturn(), "\n";

function changeType() {
    yield 1;
    yield 2;
    yield 'bad';
    echo "last\n";
    yield 4;
}
function consume($g) {
    $total = 0;
    try {
        foreach ($g as $number) $total += $number;
    } catch (TypeError $e) {
        echo "$total ", $g->key(), " ", $g->current(), "\n";
        $g->next();
        echo $g->current(), "\n";
    }
}
consume(changeType());

function changeReceiver($g, $other) {
    $g->rewind();
    $other->rewind();
    $first = $g;
    for ($i = 1; $i < 5; ++$i) {
        $g->send($i);
        $g = $other;
    }
    echo $first->key(), " ", $other->key(), "\n";
}
changeReceiver(collect(10), collect(10));
--EXPECT--
100000 100000
Cannot rewind a generator that was already run
aborted
bool(false)
bool(false)
10
10
3 2 bad
last
4
1 3
