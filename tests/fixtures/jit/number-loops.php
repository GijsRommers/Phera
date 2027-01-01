<?php
// Loops that only calculate, left at each kind of place. `crates/cli/tests/jit.rs`
// compares the output with PHP.
set_error_handler(function ($number, $message, $file, $line) {
    static $seen = [];
    $seen[$line] ??= 0;
    if ($seen[$line]++ < 5) echo "[$line] $message\n";
    return true;
});

function escapes(float $v, int $n) {
    $r = $v * 0.1 - 0.5; $i = 0.25;
    for ($k = 0, $z = 0.0, $Z = 0.0; $t = $z * $z - $Z * $Z + $r, $Z = 2 * $z * $Z + $i, $z = $t, $k < $n; $k++)
        if ($z * $z + $Z * $Z > 500000) break;
    return [$k, $z > 0];
}
// The integers become floats where they no longer fit.
function grows(int $n) {
    $a = 1; $b = 3;
    for ($i = 0; $i < $n; $i++) { $a = $a * 3 + $i; $b += $a; if ($a > 1e30) $a = 1; }
    return [$a, $b];
}
function counts_over() {
    $s = 0;
    for ($i = PHP_INT_MAX - 400, $k = 0; $k < 900; $k++) { $s += $k & 7; $i++; }
    return [$s, $i];
}
function not_a_number(int $n) {
    $x = 1.5; $c = 0;
    for ($i = 0; $i < $n; $i++) {
        if ($x == $x) $c++;
        if ($x < 2 || $x > 2) $c += 2;
        if ($i === 400) $x = INF - INF;
        $x = $x * 1.0;
    }
    return [$c, $x];
}
function divides(int $n, int $d) {
    $s = 0.5; $i = 0;
    try { for (; $i < $n; $i++) { $d--; $s += 8 / $d; } }
    catch (DivisionByZeroError $e) { return [$i, $s, $d, $e->getMessage(), $e->getLine()]; }
    return [$i, $s, $d];
}
function modulo(int $n, int $d) {
    $s = 1; $i = 0;
    try { for (; $i < $n; $i++) { $s = ($s * 31 + $i) % $d; $d -= 1; $s += 1; } }
    catch (DivisionByZeroError $e) { return [$i, $s, $d, $e->getMessage()]; }
    return [$i, $s, $d];
}
// Another kind halfway: native code is made again for it, or left.
function changes(int $n, $to) {
    $x = 1; $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $x; if ($i === 700) $x = $to; $s = $s - $x; $s += 1; }
    return [$s, $x];
}
function unset_variable(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $i & 3; if ($i > $n - 3) $s += $later; if ($i == $n - 2) $later = 5; }
    return $s;
}
function nested(int $n) {
    $s = 0; $f = 0.0;
    for ($i = 0; $i < 20; $i++) {
        for ($j = 0; $j < 3; $j++) {
            for ($k = 0; $k < $n; $k++) { $s = ($s + $i * $k + $j) % 1000003; $f += 0.5; $s += 1; }
            if ($s & 1) continue 2;
        }
        $f -= $s;
    }
    return [$s, $f];
}
function skips(int $n) {
    $s = 0; $i = 0;
    while (true) {
        $i++;
        if ($i % 3 === 0) continue;
        if ($i >= $n) break;
        $s += $i % 3 === 1 ? $i : -1;
    }
    return [$s, $i];
}
// Too short to be worth it, then long, then short again.
function lengths(int $n) { $a = 1; $b = 0; for ($i = 0; $i < $n; $i++) { $b += $a ^ $i; $a = $b & 1023; $b -= 1; } return $a + $b; }

// Properties instead of variables, also where the class has something to say.
class Plain { public $n = 0; public int $low = 0; public float $part = 0.5; }
class Magic extends Plain {
    public $asked = 0;
    function __get($name) { $this->asked++; return 1; }
    function __set($name, $value) { $this->asked += 2; }
}
function adds(Plain $p, int $n) {
    for ($i = 0; $i < $n; $i++) { $p->n += $i; $p->low = $p->n & 255; $p->part += 0.25; }
}
function resets(Plain $p, int $n) {
    for ($i = 0; $i < $n; $i++) { $p->part *= 1.01; if ($p->part > 9.5) $p->part = 0.5; }
}
function overflows(Plain $p, int $n) {
    try { for ($i = 0; $i < $n; $i++) $p->low += PHP_INT_MAX >> 9; }
    catch (TypeError $e) { return [$i, $e->getMessage()]; }
}

foreach ([1, 300, 1200] as $n) {
    for ($v = 0; $v < 12; $v++) echo json_encode(escapes($v, $n)), ' ';
    echo "\n";
}
for ($t = 0; $t < 4; $t++) {
    var_dump(grows(1500), counts_over(), not_a_number(1000));
    var_dump(divides(900, 2000), divides(900, 800), modulo(900, 2000), modulo(900, 700));
    foreach ([2, 1.5, true, null, '3', '4x'] as $to) var_dump(changes(1500, $to));
    var_dump(unset_variable(900), nested(400), skips(2000));
}
foreach ([Plain::class, Magic::class] as $class) for ($t = 0; $t < 4; $t++) {
    $p = new $class;
    adds($p, 2000);
    resets($p, 900);
    var_dump($p, overflows($p, 900), $p->low);
    $p = new $class;
    unset($p->n);
    adds($p, 300);
    var_dump($p);
}
$all = 0;
foreach ([5, 70, 100, 900, 3, 130, 170, 2500] as $n) for ($t = 0; $t < 30; $t++) $all += lengths($n);
var_dump($all);
