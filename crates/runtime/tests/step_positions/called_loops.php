<?php
class Box { public int $n = 1; }
// Both functions have the same shape, so the same instruction numbers, and
// one slow read first, after which the loop starts in `outer`, and which keeps Tier 2 from taking them at their start.
function inner($box, $rounds, $unused) {
    if ($box instanceof Box) { $unused = 5; } else { $unused = @$none; }
    $sum = 1000; $last = 1;
    for ($i = 0; $i < $rounds; ++$i) { $sum = $sum + $i; $last = $sum - $i; }
    return $sum + $last;
}
function outer($box, $rounds, $total) {
    if ($box instanceof Countable) { $total = 7; } else { $total = @$none; }
    $sum = 3; $last = 2;
    for ($i = 0; $i < $rounds; ++$i) { $sum = $sum + 1; $last = $sum - 1; }
    $total = $total + inner($box, 5000, 1);
    return [$sum, $last, $i, $total];
}
$box = new Box;
for ($n = 0; $n < 3; ++$n) { echo implode(' ', outer($box, 10 + $n, 0)), "\n"; }

// The same from a function with more registers than the loop's window holds.
eval('function wide($box) { ' . implode(' ', array_map(fn($n) => "\$v$n = $n;", range(0, 300)))
    . ' $sum = 0; for ($i = 0; $i < 300; ++$i) { $sum = $sum + $v7; }'
    . ' $list = outer($box, 20, 0); $sum = $sum + inner($box, 400, 1);'
    . ' for ($i = 0; $i < 300; ++$i) { $sum = $sum + $v300; }'
    . ' return $list[3] + $sum + $v299; }');
echo wide($box), "\n";
