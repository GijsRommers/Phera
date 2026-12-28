<?php
// Integer, bool and float loops: what stays in a machine register, and what
// leaves when it no longer can.

function sum(int $n): int {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $i * 3 % 7; }
    return $s;
}

function primes(int $limit): int {
    $count = 0;
    for ($n = 2; $n < $limit; $n++) {
        $prime = true;
        for ($d = 2; $d * $d <= $n; $d++) {
            if ($n % $d === 0) { $prime = false; break; }
        }
        if ($prime) { $count++; }
    }
    return $count;
}

function collatz(int $n): int {
    $steps = 0;
    while ($n !== 1) {
        $n = ($n & 1) === 0 ? $n >> 1 : 3 * $n + 1;
        $steps++;
    }
    return $steps;
}

// Becomes a float halfway, as PHP integers do.
function grow(int $n) {
    $x = 1;
    for ($i = 0; $i < $n; $i++) { $x = $x * 3; }
    return $x;
}

function wide(int $x): int { return $x ^ 0x5555555555555555; }

function mean(float $step, int $n): float {
    $total = 0.0;
    for ($i = 0; $i < $n; $i++) { $total += $step * $i; if ($total > 1e6) { continue; } $total -= 0.5; }
    return $total / $n;
}

function flags(int $n): string {
    $out = '';
    $even = true;
    do {
        $out .= $even ? 'e' : 'o';
        $even = !$even;
        $n--;
    } while ($n > 0);
    return $out;
}

// Every way for an integer to stop being one.
function climb($x, int $n) { for ($i = 0; $i < $n; $i++) { $x++; } return $x; }
function rise(int $x, int $n) { for ($i = 0; $i < $n; $i++) { ++$x; } return $x; }
function fall(int $x, int $n) { while ($n-- > 0) { $x--; } return $x; }
function gather(int $x, int $step, int $n) {
    for ($i = 0; $i < $n; $i++) { $x += $step; }
    return $x;
}
function spend(int $x, int $step) { $x -= $step; $left = $x - $step; return $left * 2; }
function negate(int $x) { return -$x; }
function share(int $x, int $by) { return $x / $by; }
function raise(int $x, int $to) { return $x ** $to; }
function label(int $n, array $seen): string {
    $seen[] = $n;
    $seen[$n] = $n - 1;
    foreach ($seen as $key => $value) { $n = $key + $value; }
    return 'n' . $n . ';' . implode('|', $seen) . max($n, $seen[0]);
}
function shift(int $x, int $by): int { return ($x << $by) | ($x >> $by); }

function remainder(int $a, int $b): int { return $a % $b; }

function defaults(int $a, int $step = 3, ?string $unit = null): string {
    return ($a + $step) . ($unit ?? '-');
}

function early(array $rows, int $wanted): ?int {
    foreach ($rows as $key => $row) {
        if ($row === $wanted) { return $key; }
        if ($row < 0) { break; }
    }
    return null;
}

function show($value): string {
    if (is_array($value)) {
        $parts = [];
        foreach ($value as $key => $element) { $parts[] = $key . ':' . show($element); }
        return '[' . implode(' ', $parts) . ']';
    }
    if ($value === null) { return 'null'; }
    if (is_bool($value)) { return $value ? 'true' : 'false'; }
    if (is_float($value)) { return 'float ' . $value; }
    return is_string($value) ? "'" . $value . "'" : (string) $value;
}

echo sum(1000), ' ', primes(200), ' ', collatz(27), "\n";
echo show(grow(5)), ' ', show(grow(45)), "\n";
echo wide(7), ' ', wide(wide(-9)), "\n";
echo show(mean(1.5, 100)), ' ', show(mean(2, 3)), "\n";
echo flags(7), "\n";
echo defaults(1), defaults(1, 2), defaults(1, 2, 'x'), "\n";
echo show(early([4, 5, 6], 6)), show(early([4, -1, 6], 6)), show(early([], 1)), "\n";
try { echo remainder(7, 0); } catch (DivisionByZeroError $e) { echo $e->getMessage(), "\n"; }
echo remainder(-7, 3), "\n";
$max = 9223372036854775807;
echo show(climb($max - 2, 2)), show(climb($max - 2, 4)), show(climb(1.5, 2)), show(rise($max - 2, 4)), "\n";
echo show(fall(-$max, 1)), show(fall(-$max, 3)), show(gather($max - 10, 4, 2)), show(gather($max - 10, 4, 4)), "\n";
echo show(spend(-$max, 1)), show(spend(5, 1)), show(spend(5 - $max, 3)), show(spend(-$max, 5)), "\n";
echo show(negate(5)), show(negate(-$max - 1)), show(share(6, 3)), show(share(7, 2)), show(raise(3, 4)), show(raise(9, 30)), "\n";
echo label(7, []), ' ', label(1 << 50, [1 << 60]), "\n";
echo shift(5, 2), ' ', shift(1, 70), ' ', shift(-8, 63), "\n";
try { echo share(1, 0); } catch (DivisionByZeroError $e) { echo $e->getMessage(), "\n"; }
echo show(["a" => "b", 3, [true, null]]), show(str_repeat("c", 3)), "
";
