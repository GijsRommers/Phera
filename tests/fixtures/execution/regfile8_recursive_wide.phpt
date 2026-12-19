--TEST--
regfile8_recursive_wide: recursive frames, suspended generators and fibers carrying wide ints, references, destructor ordering and COW
--FILE--
<?php
class Trace {
    public function __construct(private string $tag) {}
    public function __destruct() { echo "destruct:$this->tag\n"; }
}

function recurse(int $n, int $wide, array &$ref): int {
    $guard = new Trace("g$n");
    $copy = $ref;
    $copy[] = $n;                        // COW: must not touch $ref
    if ($n > 0) {
        return recurse($n - 1, $wide, $ref) + $n;
    }
    $ref[] = 'leaf';                     // write through the shared reference
    return $wide;
}

$ref = [PHP_INT_MAX];
$sum = recurse(3, 1 << 62, $ref);
echo "sum=$sum\n";
echo 'ref=', json_encode($ref), "\n";

function gen(int $n, int $wide) {
    $guard = new Trace("h$n");
    $snap = $wide ^ $n;
    if ($n > 0) {
        $inner = yield from gen($n - 1, $wide + 3);
        return $snap + $inner;
    }
    yield $snap;
    return $snap;
}

$g = gen(2, 1 << 40);
foreach ($g as $v) {
    echo "yield=$v\n";
}
echo 'gen=', $g->getReturn(), "\n";
unset($g);

$fiber = new Fiber(function (int $wide): int {
    $guard = new Trace('fiber');
    $a = Fiber::suspend($wide + 1);
    $b = Fiber::suspend($a + 2);
    return $b + 4;
});
$s1 = $fiber->start(1 << 60);
echo "s1=$s1\n";
$s2 = $fiber->resume($s1 + 100);
echo "s2=$s2\n";
$fiber->resume($s2 + 1000);
echo 'fiber=', $fiber->getReturn(), "\n";
--EXPECT--
destruct:g0
destruct:g1
destruct:g2
destruct:g3
sum=4611686018427387910
ref=[9223372036854775807,"leaf"]
yield=1099511627782
destruct:h0
destruct:h1
destruct:h2
gen=3298534883338
s1=1152921504606846977
s2=1152921504606847079
destruct:fiber
fiber=1152921504606848083
