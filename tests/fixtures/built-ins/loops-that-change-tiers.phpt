--TEST--
Loops that keep changing tiers run every round once
--FILE--
<?php
// Loops that meet a value the faster tier does not take, every round or now
// and then. Each counts its rounds, so that a repeated or lost one shows.
class Log { public int $n = 0; public array $seen = []; public function hit(int $i): int { $this->n++; return $i; } }
// 1: every round leaves (a string key), one long loop
function every_round(int $rounds, array $map, Log $log): int {
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) { $log->n++; $sum += $map['b']; $k = 'a'; $sum += $map[$k]; }
    return $sum;
}
// 2: the same in short loops, called often: each may be entered and left once
function short_loop(int $rounds, array $map, string $k, Log $log): int {
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) { $log->n++; $sum += $map[$k]; }
    return $sum;
}
// 3: leaves once per $gap rounds, just often enough to look worth it
function now_and_then(int $rounds, int $gap, array $list, array $map, Log $log): int {
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $log->n++;
        if ($i % $gap === 0) { $k = 'a'; $sum += $map[$k]; } else { $sum += $list[$i % 4]; }
    }
    return $sum;
}
// 4: the callee leaves, the caller's loop goes on
function reads(array $map, $k) { return $map[$k]; }
function through_callee(int $rounds, array $map, Log $log): int {
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) { $log->n++; $sum += reads($map, 'a'); }
    return $sum;
}
// 5: the same place sees ints first and strings later
function changes(int $rounds, array $map, Log $log): int {
    $sum = 0; $k = 0;
    for ($i = 0; $i < $rounds; $i++) { $log->n++; $sum += $map[$k]; if ($i === 5000) { $k = 'a'; } }
    return $sum;
}
$map = [7, 'a' => 3, 'b' => 4];
$list = [1, 2, 3, 4];
$log = new Log;
echo every_round(20000, $map, $log), ' ', $log->n, "\n";
for ($sum = 0, $j = 0; $j < 300; $j++) { $sum += short_loop(70, $map, 'a', $log); }
echo $sum, ' ', $log->n, "\n";
foreach ([65, 130, 200, 1000] as $gap) { echo now_and_then(10000, $gap, $list, $map, $log), ' ', $log->n, "\n"; }
echo through_callee(20000, $map, $log), ' ', $log->n, "\n";
echo changes(20000, $map, $log), ' ', $log->n, "\n";
--EXPECT--
140000 20000
63000 41000
25079 51000
25078 61000
25100 71000
25020 81000
60000 101000
80004 121000
