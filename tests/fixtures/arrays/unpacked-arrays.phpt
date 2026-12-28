--TEST--
Unpacking arrays into an array: references, keys, pointers, errors and destructors
--FILE--
<?php
function show(string $what, mixed $value): void { echo $what, ': ', json_encode($value), "\n"; }
class Gone { function __construct(public string $name) {} function __destruct() { echo "gone $this->name\n"; } }
function items() { yield 'q' => 1; yield 2; }

function references(): void {
    $x = 1; $a = [&$x]; unset($x);
    $b = [...$a]; $b[0] = 5; show('only reference, list', [$a, $b]);
    $x = 1; $a = ['k' => &$x]; unset($x);
    $b = [...$a]; $b['k'] = 5; show('only reference, map', [$a, $b]);
    $b = ['i' => 0, ...$a]; $b['k'] = 6; show('only reference, onto', [$a, $b]);
    $x = 1; $a = [&$x, 'k' => &$x];
    $b = [...$a, ...$a]; $b[0] = 5; $b['k'] = 6; show('live reference', [$a, $b, $x]);
    $a = [1, 2]; $r = &$a; show('variable by reference', [...$a, ...$r]);
}

function keys(): void {
    $a = [3 => 'a', 7 => 'b']; $b = [...$a]; $b[] = 'c'; show('sparse', $b);
    $a = [1, 2, 3]; unset($a[2]); $b = [...$a, ...$a]; $b[] = 'c'; show('hole', $b);
    $a = ['x' => 2, 'y' => 3, 5 => 4]; show('replaced in place', ['x' => 1, ...$a, 'z' => 1, ...[5, 6], ...$a]);
    $k = str_repeat('x', 1); show('computed key', [...['x' => 1, 'w' => 2], ...[$k => 3, $k . 'y' => 4]]);
    show('computed key 2', [...[$k => 1], ...['x' => 2], ...[$k => 3]]);
    $big = array_combine(array_map(fn ($i) => "k$i", range(1, 12)), range(1, 12));
    show('many', [...$big, ...['k3' => 'n', 'l' => 1], ...[7, 8], ...$big]);
    show('negative', [-5 => 1, ...[-3 => 1]]);
    show('empty', [...[], ...[]]); $b = [...[]]; $b[] = 1; show('empty, appended', $b);
}

function pointer(): void {
    $a = [1, 2, 3]; next($a); $e = [];
    $b = [...$a, ...$e]; show('pointer', [current($a), current($b)]);
    $b[] = 4; show('copy', [$a, $b]);
    foreach ($a as $k => &$v) { $c = [...$a]; $c[] = $v; $v *= 2; } unset($v); show('in a loop by reference', [$a, $c]);
}

function errors(): void {
    foreach ([fn ($n = null) => [...[1], ...$n], fn ($n = 5) => ["a" => 1, ...$n], fn ($n = "s") => [...$n], fn () => [PHP_INT_MAX => 1, 'b' => 2, ...['c' => 3, 4]]] as $make) {
        try { show('made', $make()); } catch (Error $error) { echo get_class($error), ': ', $error->getMessage(), "\n"; }
    }
}

function destructors(): void {
    $a = ['o' => new Gone('one')]; $b = [...$a, ...['o' => 1]]; $a = null; show('after one', $b);
    $c = ['o' => new Gone('two'), ...['o' => 2]]; show('after two', $c);
    for ($i = 0; $i < 2; $i++) { $d = [...[new Gone("round $i")]]; echo "round\n"; }
    $d = [...[], ...[1]]; echo "end\n";
}

function others(): void {
    show('traversable', [...[1], ...items(), ...new ArrayIterator(['q' => 3, 4]), ...['q' => 5]]);
    $a = ['x' => 1]; $a = [...$a, ...$a, ...['y' => $a]]; show('itself', $a);
    $l = [1, 2]; show('merge', [array_merge($l, []), array_merge($a, $l), array_merge($l, $a, $l), array_merge(...[$a, ['x' => 9]])]);
}

// Every array and iterator before, between and after every other: the same as
// adding their elements one at a time.
function mixtures(): void {
    $kinds = [
        'list' => fn () => [3], 'map' => fn () => ['x' => 1, 'y' => 2], 'both' => fn () => [5 => 'five', 'x' => 6], 'empty' => fn () => [],
        'iterator' => fn () => new ArrayIterator(['x' => 7, 8]), 'empty iterator' => fn () => new ArrayIterator([]),
        'generator' => fn () => (function () { yield 'y' => 9; yield 10; })(), 'empty generator' => fn () => (function () { yield from []; })(),
    ];
    $a = ['x' => 1]; $c = [3];
    foreach (['iterator', 'empty iterator', 'generator', 'empty generator'] as $kind) {
        show("map, $kind, list", [...$a, ...$kinds[$kind](), ...$c]);
        show("list, $kind, map", [...$c, ...$kinds[$kind](), ...$a]);
    }
    $count = 0;
    foreach ($kinds as $n1 => $first) foreach ($kinds as $n2 => $second) foreach ($kinds as $n3 => $third) foreach ($kinds as $n4 => $fourth) {
        $want = [];
        foreach ([$first, $second, $third, $fourth] as $make) foreach ($make() as $key => $value) { if (is_int($key)) $want[] = $value; else $want[$key] = $value; }
        $p = $first(); $q = $second(); $r = $third(); $s = $fourth();
        $got = [...$p, ...$q, ...$r, ...$s];
        $p = $first(); $q = $second(); $r = $third(); $s = $fourth();
        $onto = ['i' => 0, ...$p, ...$q, ...$r, ...$s];
        if ($got !== $want || $onto !== ['i' => 0] + $want) show("$n1, $n2, $n3, $n4", [$want, $got, $onto]);
        $count++;
    }
    show('mixtures', $count);
}

foreach (['references', 'keys', 'pointer', 'errors', 'destructors', 'others', 'mixtures'] as $test) { for ($i = 0; $i < 2; $i++) $test(); }
--EXPECT--
only reference, list: [[1],[5]]
only reference, map: [{"k":1},{"k":5}]
only reference, onto: [{"k":1},{"i":0,"k":6}]
live reference: [{"0":6,"k":6},{"0":6,"k":6,"1":6},6]
variable by reference: [1,2,1,2]
only reference, list: [[1],[5]]
only reference, map: [{"k":1},{"k":5}]
only reference, onto: [{"k":1},{"i":0,"k":6}]
live reference: [{"0":6,"k":6},{"0":6,"k":6,"1":6},6]
variable by reference: [1,2,1,2]
sparse: ["a","b","c"]
hole: [1,2,1,2,"c"]
replaced in place: {"x":2,"y":3,"0":4,"z":1,"1":5,"2":6,"3":4}
computed key: {"x":3,"w":2,"xy":4}
computed key 2: {"x":3}
many: {"k1":1,"k2":2,"k3":3,"k4":4,"k5":5,"k6":6,"k7":7,"k8":8,"k9":9,"k10":10,"k11":11,"k12":12,"l":1,"0":7,"1":8}
negative: {"-5":1,"-4":1}
empty: []
empty, appended: [1]
sparse: ["a","b","c"]
hole: [1,2,1,2,"c"]
replaced in place: {"x":2,"y":3,"0":4,"z":1,"1":5,"2":6,"3":4}
computed key: {"x":3,"w":2,"xy":4}
computed key 2: {"x":3}
many: {"k1":1,"k2":2,"k3":3,"k4":4,"k5":5,"k6":6,"k7":7,"k8":8,"k9":9,"k10":10,"k11":11,"k12":12,"l":1,"0":7,"1":8}
negative: {"-5":1,"-4":1}
empty: []
empty, appended: [1]
pointer: [2,1]
copy: [[1,2,3],[1,2,3,4]]
in a loop by reference: [[2,4,6],[2,4,6,3]]
pointer: [2,1]
copy: [[1,2,3],[1,2,3,4]]
in a loop by reference: [[2,4,6],[2,4,6,3]]
Error: Only arrays and Traversables can be unpacked, null given
Error: Only arrays and Traversables can be unpacked, int given
Error: Only arrays and Traversables can be unpacked, string given
Error: Cannot add element to the array as the next element is already occupied
Error: Only arrays and Traversables can be unpacked, null given
Error: Only arrays and Traversables can be unpacked, int given
Error: Only arrays and Traversables can be unpacked, string given
Error: Cannot add element to the array as the next element is already occupied
gone one
after one: {"o":1}
gone two
after two: {"o":2}
round
gone round 0
round
gone round 1
end
gone one
after one: {"o":1}
gone two
after two: {"o":2}
round
gone round 0
round
gone round 1
end
traversable: {"0":1,"q":5,"1":2,"2":4}
itself: {"x":1,"y":{"x":1}}
merge: [[1,2],{"x":1,"y":{"x":1},"0":1,"1":2},{"0":1,"1":2,"x":1,"y":{"x":1},"2":1,"3":2},{"x":9,"y":{"x":1}}]
traversable: {"0":1,"q":5,"1":2,"2":4}
itself: {"x":1,"y":{"x":1}}
merge: [[1,2],{"x":1,"y":{"x":1},"0":1,"1":2},{"0":1,"1":2,"x":1,"y":{"x":1},"2":1,"3":2},{"x":9,"y":{"x":1}}]
map, iterator, list: {"x":7,"0":8,"1":3}
list, iterator, map: {"0":3,"x":1,"1":8}
map, empty iterator, list: {"x":1,"0":3}
list, empty iterator, map: {"0":3,"x":1}
map, generator, list: {"x":1,"y":9,"0":10,"1":3}
list, generator, map: {"0":3,"y":9,"1":10,"x":1}
map, empty generator, list: {"x":1,"0":3}
list, empty generator, map: {"0":3,"x":1}
mixtures: 4096
map, iterator, list: {"x":7,"0":8,"1":3}
list, iterator, map: {"0":3,"x":1,"1":8}
map, empty iterator, list: {"x":1,"0":3}
list, empty iterator, map: {"0":3,"x":1}
map, generator, list: {"x":1,"y":9,"0":10,"1":3}
list, generator, map: {"0":3,"y":9,"1":10,"x":1}
map, empty generator, list: {"x":1,"0":3}
list, empty generator, map: {"0":3,"x":1}
mixtures: 4096
