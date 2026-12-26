--TEST--
A foreach by value in hot code: positions, copies, references, exceptions and destructors
--FILE--
<?php
// Every function runs often enough, or long enough, for the faster tier to
// take its loops over, and does something that must stay exact when it does.
class Loud { function __construct(public string $name) {} function __destruct() { echo "~{$this->name} "; } }
class Bag implements IteratorAggregate { function __construct(private array $in) {} function getIterator(): Iterator { return new ArrayIterator($this->in); } }
class Plain { public $a = 1; public $b = 2; protected $c = 3; }
function hot(callable $run) { $last = null; for ($i = 0; $i < 300; $i++) { $last = $run($i); } echo json_encode($last), "\n"; }
$list = range(1, 40);
$holes = $list; unset($holes[0], $holes[7], $holes[39]);
$map = []; foreach ($list as $n) { $map["k$n"] = $n; } $map[7] = 7; unset($map['k3']);

function sum(array $a) { $s = 0; foreach ($a as $v) { $s += $v; } return $s; }
function keys_and_values(array $a) { $s = 0; $n = 0; foreach ($a as $k => $v) { $s += $v; $n += strlen((string) $k); } return [$s, $n, $k, $v]; }
hot(fn() => [sum($list), sum($holes), sum($map), sum([]), sum([1.5, true, null, 2])]);
hot(fn() => [keys_and_values($list), keys_and_values($holes), keys_and_values($map)]);

// nested loops, over levels
function grid(array $rows) {
    $s = 0; $seen = 0;
    foreach ($rows as $y => $row) {
        foreach ($row as $x => $cell) {
            if ($cell === 3) { continue 2; }
            if ($cell === 90) { break 2; }
            $s += $cell * $y + $x; $seen++;
        }
        $s += 1000;
    }
    return [$s, $seen, $y, $x];
}
hot(fn() => grid([[1, 2], [1, 2, 3, 4], [5, 6], [1, 90, 2], [100]]));

// the loop goes on over the array as it was
function grows(array $a) { $n = 0; foreach ($a as $k => $v) { $a[] = $v; $a[$k] = 0; if ($n++ > 100) { return 'endless'; } } return [count($a), $n, array_sum($a)]; }
function drops(array $a) { $s = 0; foreach ($a as $k => $v) { unset($a[$k + 1]); $s += $v; } return [$s, count($a)]; }
function replaced(array $a) { $s = 0; foreach ($a as $v) { $a = 5; $s += $v; } return [$s, $a]; }
hot(fn() => [grows($list), drops($list), replaced($list), count($list)]);

// leaving in the middle: a string key, in the inner loop and between the loops
function leaves(array $rows, array $by) {
    $s = 0;
    foreach ($rows as $i => $row) {
        $rows[$i] = null;
        foreach ($row as $j => $name) { $row[] = $name; $s += $by[$name] * ($i + 1) + $j; }
        $s += $by['b'];
    }
    return [$s, $rows, count($row)];
}
hot(fn() => leaves([['a', 'b'], ['b'], [], ['c', 'a', 'a']], ['a' => 1, 'b' => 10, 'c' => 100]));

// a loop variable that is a reference, and elements that are
function into_reference(array $a) { $x = 0; $r = &$x; $s = 0; foreach ($a as $x) { $s += $r; } unset($r); return [$s, $x]; }
function key_reference(array $a) { $k = 0; $r = &$k; $s = ''; foreach ($a as $k => $v) { $s .= $r; } return $s; }
function elements(array $a) { $one = &$a[1]; $s = 0; foreach ($a as $v) { $one = 50; $s += $v; } return $s; }
hot(fn() => [into_reference([1, 2, 3]), key_reference(['x' => 1, 5 => 2]), elements([1, 2, 3])]);

// by reference, and over what is no array, in the same function
function mixed(array $a, $others) {
    $s = 0;
    foreach ($a as &$v) { $v *= 2; } unset($v);
    foreach ($others as $other) { foreach ($other as $k => $v) { $s += $v; } }
    foreach ($a as $v) { $s += $v; }
    return $s;
}
function values() { yield 1; yield 2; }
hot(fn() => mixed([1, 2, 3], [[1, 2], new Bag([3, 4]), new Plain, values()]));

// returning from inside, a call to itself from inside
function find(array $a, $want) { foreach ($a as $k => $row) { foreach ($row as $v) { if ($v === $want) { return $k; } } } return null; }
function depth(array $tree) { $most = 0; foreach ($tree as $branch) { if ($branch !== 1) { $d = depth($branch); if ($d > $most) { $most = $d; } } } return $most + 1; }
hot(fn() => [find([[1, 2], [3], [4, 5]], 5), find([[1]], 9), depth([1, [1, [1, [], 1]], [1]])]);

// exceptions pass through running loops
function thrower(array $a, $at) { foreach ($a as $k => $v) { if ($k === $at) { throw new Exception("at $k"); } } return $k; }
function through(array $a) { $s = 0; foreach ($a as $v) { $s += thrower([1, 2, 3], $v); } return $s; }
hot(function ($i) { try { return through($i % 2 ? [9, 1, 9] : [9, 9]); } catch (Exception $e) { return [$e->getMessage(), $e->getLine(), count($e->getTrace())]; } });

// one long loop, longer than a turn
function long(array $a, int $rounds) { $s = 0; for ($i = 0; $i < $rounds; $i++) { foreach ($a as $k => $v) { $s += $v * $k; } } return $s; }
echo long($list, 5000), "\n";
$big = range(0, 200000); echo sum($big), ' ', json_encode(keys_and_values($big)), "\n"; unset($big);

// when destructors run
function loud(int $n) { $all = []; for ($i = 0; $i < $n; $i++) { $all[] = new Loud("$n.$i"); } return $all; }
function walk_loud(int $n, int $stop) { foreach (loud($n) as $i => $one) { echo $one->name, ' '; if ($i === $stop) { break; } } echo '| '; $one = null; echo "|\n"; }
function takes_apart(array $a) { foreach ($a as $k => $one) { unset($a[$k]); $one = null; echo $k, ' '; } echo "end\n"; }
for ($i = 0; $i < 3; $i++) { walk_loud(3, 9); walk_loud(3, 1); takes_apart(loud(2)); }
$total = 0; for ($i = 0; $i < 3000; $i++) { foreach ($list as $v) { $total += $v; } } echo $total, "\n";
walk_loud(2, 0); takes_apart(loud(3));

// what cannot be walked
function odd($what) { $n = 0; foreach ($what as $v) { $n++; } return $n; }
set_error_handler(function ($no, $text, $file, $line) { static $n = 0; if (++$n % 100 === 1) { echo "$text on $line\n"; } return true; });
hot(fn($i) => [odd($i % 2 ? null : [1]), odd(5), odd($list)]);
function unset_one() { foreach ($nothing as $v) { } return 'done'; }
hot(fn() => unset_one());
--EXPECT--
[820,771,824,0,4.5]
[[820,70,39,40],[771,66,38,39],[824,110,7,7]]
[2031,7,3,1]
[[80,40,820],[820,1],[820,5],40]
[483,[null,null,null,null],6]
[[6,3],"x5",54]
28
[2,null,4]
["at 1",73,4]
106600000
20000100000 [20000100000,1088896,200000,200000]
3.0 3.1 3.2 ~3.0 ~3.1 | ~3.2 |
3.0 3.1 ~3.0 ~3.2 | ~3.1 |
0 1 ~2.0 ~2.1 end
3.0 3.1 3.2 ~3.0 ~3.1 | ~3.2 |
3.0 3.1 ~3.0 ~3.2 | ~3.1 |
0 1 ~2.0 ~2.1 end
3.0 3.1 3.2 ~3.0 ~3.1 | ~3.2 |
3.0 3.1 ~3.0 ~3.2 | ~3.1 |
0 1 ~2.0 ~2.1 end
2460000
2.0 ~2.1 | ~2.0 |
0 1 2 ~3.0 ~3.1 ~3.2 end
foreach() argument must be of type array|object, int given on 91
foreach() argument must be of type array|object, null given on 91
foreach() argument must be of type array|object, int given on 91
foreach() argument must be of type array|object, int given on 91
foreach() argument must be of type array|object, null given on 91
[0,0,40]
Undefined variable $nothing on 94
Undefined variable $nothing on 94
Undefined variable $nothing on 94
Undefined variable $nothing on 94
Undefined variable $nothing on 94
Undefined variable $nothing on 94
"done"
