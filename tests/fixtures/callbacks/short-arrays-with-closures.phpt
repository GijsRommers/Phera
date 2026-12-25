--TEST--
Built-ins over a few elements with a closure: releases, changes, nesting and errors
--FILE--
<?php
// A built-in over a few elements with a closure: where the captured objects
// are released, what the callback may change meanwhile, and nested calls.
class Tracked
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~{$this->name} "; }
}

function capturing(string $name): Closure
{
    $tracked = new Tracked($name);
    return function ($x) use ($tracked) { $odd = $x & 1; return $odd; };
}

function released(): void
{
    $kept = new Tracked('kept');
    echo json_encode(array_filter([1, 2, 3], capturing('filter'))), "\n";
    echo json_encode(array_filter([], capturing('empty filter'))), "\n";
    echo json_encode(array_map(capturing('map'), [1, 2])), "\n";
    echo json_encode(array_any([1, 2], capturing('any'))), "\n";
    echo json_encode(array_all([], capturing('empty all'))), "\n";
    $list = [new Tracked('first'), new Tracked('second')];
    $list = array_filter($list, function ($item) { $keep = $item->name === 'second'; return $keep; });
    echo count($list), "\n";
    array_map(function ($n) { $made = new Tracked("made $n"); return $made; }, [1, 2]);
    echo "discarded\n";
}

function changed(): void
{
    $a = [1, 2, 3];
    $r = array_map(function ($x) use (&$a) { $a[] = $x; $n = count($a); return $n; }, $a);
    echo json_encode([$a, $r]), "\n";
    $a = [1, 2, 3];
    $r = array_filter($a, function ($x) use (&$a) { unset($a[$x]); $keep = $x != 2; return $keep; });
    echo json_encode([$a, $r]), "\n";
    $a = [3, 2, 1];
    usort($a, function ($x, $y) use (&$a) { $a = ['gone']; $order = $x - $y; return $order; });
    echo json_encode($a), "\n";
    $b = 5;
    $a = [&$b, 2];
    $r = array_filter($a, function ($x) { $keep = $x; return $keep; });
    $b = 100;
    echo json_encode($r), "\n";
    $f = function ($x) use (&$f) { $f = null; $same = $x; return $same; };
    echo json_encode([array_filter([1, 2, 3], $f), $f]), "\n";
    $a = [1, 2, 3];
    array_walk($a, function ($x, $k) use (&$a) { if ($k === 0) { unset($a[1]); } echo $x, ' '; });
    echo json_encode($a), "\n";
    $f = function ($x) use ($b) { $b += $x; return $b; };
    echo json_encode(array_map($f, [1, 2, 3])), "\n";
}

function nested(int $depth): array
{
    return $depth === 0 ? [0] : array_map(function ($x) use ($depth) {
        $inner = nested($depth - 1);
        return [$x, $inner];
    }, [1, 2]);
}

function throwing(string $name, int $at): void
{
    $callback = function ($x) use ($at) { if ($x === $at) { throw new LogicException("at $at"); } $y = $x; return $y; };
    try {
        echo json_encode($name === 'array_map' ? $name($callback, [1, 2, 3]) : $name([1, 2, 3], $callback)), ' ';
    } catch (LogicException $error) {
        echo $error->getMessage(), ' in ', $error->getTrace()[1]['function'], ' ';
    }
}

function suspended(): void
{
    $fiber = new Fiber(function () {
        $map = array_map(function ($x) { $sent = Fiber::suspend($x); return $sent; }, [1, 2]);
        $filter = array_filter([1, 2, 3], function ($x) { $sent = Fiber::suspend("f$x"); return $sent; });
        return [$map, $filter];
    });
    $n = 0;
    for ($value = $fiber->start(); !$fiber->isTerminated(); $value = $fiber->resume($n++)) {
        echo $value, ' ';
    }
    echo json_encode($fiber->getReturn()), "\n";
}

for ($round = 0; $round < 2; $round++) {
    released();
    changed();
    echo json_encode(nested(2)), "\n";
    foreach ([1, 2, 3, 4] as $at) {
        foreach (['array_map', 'array_filter', 'array_find', 'array_all'] as $name) {
            throwing($name, $at);
        }
        echo "\n";
    }
    suspended();
}

$x = [];
for ($i = 0; $i < 70000; $i++) {
    $x = array_filter([$i, 0], function ($v) { $keep = $v; return $keep; });
}
echo json_encode($x), "\n";
echo "end\n";
--EXPECT--
~filter {"0":1,"2":3}
~empty filter []
~map [1,0]
~any true
~empty all true
~first 1
~made 1 ~made 2 discarded
~kept ~second [[1,2,3,1,2,3],[4,5,6]]
[[1],{"0":1,"2":3}]
[1,2,3]
[100,2]
[[1,2,3],null]
1 3 {"0":1,"2":3}
[101,102,103]
[[1,[[1,[0]],[2,[0]]]],[2,[[1,[0]],[2,[0]]]]]
at 1 in array_map at 1 in array_filter at 1 in array_find at 1 in array_all 
at 2 in array_map at 2 in array_filter 1 at 2 in array_all 
at 3 in array_map at 3 in array_filter 1 at 3 in array_all 
[1,2,3] [1,2,3] 1 true 
1 2 f1 f2 f3 [[0,1],[1,2,3]]
~filter {"0":1,"2":3}
~empty filter []
~map [1,0]
~any true
~empty all true
~first 1
~made 1 ~made 2 discarded
~kept ~second [[1,2,3,1,2,3],[4,5,6]]
[[1],{"0":1,"2":3}]
[1,2,3]
[100,2]
[[1,2,3],null]
1 3 {"0":1,"2":3}
[101,102,103]
[[1,[[1,[0]],[2,[0]]]],[2,[[1,[0]],[2,[0]]]]]
at 1 in array_map at 1 in array_filter at 1 in array_find at 1 in array_all 
at 2 in array_map at 2 in array_filter 1 at 2 in array_all 
at 3 in array_map at 3 in array_filter 1 at 3 in array_all 
[1,2,3] [1,2,3] 1 true 
1 2 f1 f2 f3 [[0,1],[1,2,3]]
[69999]
end
