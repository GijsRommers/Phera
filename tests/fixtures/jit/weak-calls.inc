<?php
final class Weak {
    public float $sum = 0.0;
    function add(float $by): float { $this->sum += $by; return $this->sum; }
    function whole(int $v): int { return $v; }
}
function weak_loop(Strict $w, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $w->add($i);
        $s += $w->whole($i === $at ? '5' : $i);
    }
    return [$s, $w->sum];
}
function weak_result(Strict $w, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $w->add($i);
        $s += $w->half($i);
    }
    return [$s, $w->sum];
}
