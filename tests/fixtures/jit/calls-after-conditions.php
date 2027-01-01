<?php
// Calls and `new` that only some rounds of a native loop do. What a condition
// leaves in a temporary differs between the ways through the round, and only
// what nothing reads any more may be forgotten.
// `crates/cli/tests/jit.rs` compares the output with PHP.
class T {}
class Point {
    public $tag = null;
    function __construct(public $x, public $y = 1) {}
    function sum() { return $this->x + $this->y; }
    function put($by) { $this->x = $by; $this->y += $by ?? 2; }
}
function low($i) { return $i & 7; }
function half($i) { return $i * 0.5; }
function odd($i) { return $i % 2 === 1; }
function none($i) { $i++; }
function strict(int $i): int { return $i + 1; }
function next_ids() { $all = [new T, new T, new T, new T]; return implode(' ', array_map(spl_object_id(...), $all)); }

function skipped(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $s += low($i); } $s += low(1); } return $s; }
function either(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $s += low($i); } else { $s += half($i) * 2 > 9 ? 1 : 2; } } return $s; }
function chained(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 5 === 0) { $s += low($i); } elseif ($i % 5 === 1) { $s -= low($i + 1); } elseif (odd($i)) { none($i); } else { $s++; } } return $s; }
function inside(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 2) { if ($i % 3) { $s += low($i); } else { $s += low($i) * 2; } } $s += $i % 4; } return $s; }
function onward(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 1) continue; $s += low($i); if ($i % 5 === 2) continue; $s += low($i + 1) * 3; } return $s; }
function whiles(int $n) { $s = 0; $i = 0; while ($i < $n) { $i++; if ($i % 3 === 1) { continue; } $s += low($i); if (odd($i)) { $s++; continue; } $s += $i % 2; } return $s; }
function until(int $n) { $s = 0; for ($i = 0; ; $i++) { if ($i % 4 === 0) { $s += low($i); } if ($i >= $n) break; if ($s % 7 === 3) { $s += low(3); } } return [$s, $i]; }
function both(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0 && low($i) > 2 || odd($i) && $i % 7 !== 1) { $s += low($i); } } return $s; }
function matched(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += match ($i % 4) { 0 => low($i), 1 => 5, 2 => strict($i), default => -1 }; } return $s; }
// Here the temporary is read: a value of another kind for each way.
function ternary(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i % 3 ? low($i) : 0.5; $v = $i % 2 ? half($i) : low($i); $s += $v; } return [$s, $v]; }
// The same in only some rounds, so that the others stay native.
function mixed(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += low($i); if ($i % 50 === 49) { $s += $i % 3 ? low($i) : 0.5; } } return $s; }
function methods(int $n) { $s = 0; $p = new Point(1, 2); for ($i = 0; $i < $n; $i++) { $s += $p->sum(); if ($i % 50 === 49) { $p->put($i % 3 ? low($i) : 0.5); } if ($i % 70 === 69) { $p->put($i % 4 ? null : $i); $p->put(3); } } return [$s, $p]; }
function argument(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += strict($i % 3 === 0 ? low($i) : $i % 5); $s += low(odd($i) ? 1 : low($i)); } return $s; }
function nulls(int $n) { $s = 0; $p = null; for ($i = 0; $i < $n; $i++) { $v = $i % 9 ? $i : null; $s += $v ?? low($i); if ($i % 4 === 0) { $s += low($v ?? 3); } } return [$s, $v]; }
// A variable that some rounds change, also in kind, stays what it is.
function variables(int $n) { $s = 0; $a = 1; $b = null; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $a = low($i); } if ($i % 7 === 6) { $b = half($i); } $s += $a; if ($i % 50 === 49) { unset($a); $a = 2; } } return [$s, $a, $b, get_defined_vars()]; }

// Nothing reads `$b` by name, and it is still there afterwards.
function seen(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += low($i); if ($i % 50 === 49) { if ($i % 3) { $b = half($i); } else { $b = $i; } } } return get_defined_vars(); }
function some(int $n) { $s = 0; $p = new Point(0); for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $p = new Point($i); } $s += $p->x; } return [$s, $p, next_ids()]; }
function changed(int $n) { $s = 0; $p = new Point(0); for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $p = new Point($i); } else { $p->x = $p->x + 1; } $s += $p->sum(); } return [$s, $p, next_ids()]; }
function two(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 2) { $p = new Point($i); $q = new Point(1); } else { $q = new Point(2); $p = new Point($i, 3); } $s += $p->sum() + $q->x; } return [$s, $p, $q, next_ids()]; }
function gone(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $p = new Point($i); $s += $p->sum(); unset($p); } $q = new Point($i); $s += $q->x; } return [$s, isset($p), $q, next_ids()]; }
function unused(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $s += (new Point($i))->sum(); } if ($i % 5 === 1) { new Point($i); } $s += low($i); } return [$s, next_ids()]; }

// The native part stops after the two ways have come together again.
function stops(int $n, int $at) {
    $s = 0; $p = new Point(0);
    for ($i = 0; $i < $n; $i++) {
        if ($i % 3 === 0) { $s += low($i); $p = new Point($i); }
        if ($i === $at) { echo $i, ' ', $s, ' ', spl_object_id($p), ' ', json_encode(get_defined_vars()), ' ', next_ids(), "\n"; }
        if ($i % 2 === 0) { $s += low($i + 1); }
    }
    return [$s, $p];
}
function throws(int $n, int $at) {
    $s = 0;
    try {
        for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $s += strict($i === $at ? 1.5 : $i); } if ($i % 2) { $s += strict($i === $at ? 'x' : $i); } }
    } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    finally { $s += $i % 5; }
    return [$s, $i];
}
function overflows(int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $s += low($i); } if ($i === $at) { $s += PHP_INT_MAX; } $s += low($i) % 3; if ($i === $at) { $s = 5; } }
    return $s;
}

function run(string $name, ...$args): void { $result = $name(...$args); echo $name, ' ', json_encode($args), ' '; var_dump($result); unset($result); echo next_ids(), "\n"; }
set_error_handler(function (int $no, string $message, string $file, int $line) { echo "[$message $line]\n"; return true; });
foreach ([300, 301, 302, 303, 304, 305, 306] as $n) {
    foreach (['skipped', 'either', 'chained', 'inside', 'onward', 'whiles', 'until', 'both', 'matched', 'ternary', 'mixed', 'methods', 'argument', 'nulls', 'variables', 'seen', 'some', 'changed', 'two', 'gone', 'unused'] as $name) run($name, $n);
    foreach ([$n - 20, $n - 21, $n - 22] as $at) foreach (['stops', 'throws', 'overflows'] as $name) run($name, $n, $at);
}
