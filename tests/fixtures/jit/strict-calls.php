<?php
declare(strict_types=1);
// Called from a file with `strict_types` to a class of one without, and back.
// `crates/cli/tests/jit.rs` compares the output with PHP.
require __DIR__ . '/weak-calls.inc';
final class Strict {
    public float $sum = 0.0;
    function add(float $by): float { $this->sum += $by; return $this->sum; }
    function whole(int $v): int { return $v; }
    function half(int $v): int { return $v === 77 ? $v / 2 : $v; }
}
function strict_loop(Weak $w, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $w->add($i);
        $s += $w->whole($i);
        if ($i === $at) $s += $w->whole(1.0);
    }
    return [$s, $w->sum];
}
foreach ([200, 300, 400] as $n) {
    foreach (['strict_loop' => new Weak, 'weak_loop' => new Strict, 'weak_result' => new Strict] as $loop => $object) {
        try {
            var_dump($loop($object, $n, $n - 9));
        } catch (TypeError $e) {
            echo $loop, ' ', preg_replace('/, called in .*/', '', $e->getMessage()), "\n";
        }
        var_dump($object->sum);
    }
}
