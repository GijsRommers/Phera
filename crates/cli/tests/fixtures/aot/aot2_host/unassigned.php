<?php

// Elements and properties of variables that have no value: never assigned,
// or given up by `unset()` before.

set_error_handler(function (int $level, string $message): bool {
    echo "[$message]";
    return true;
});

class Box
{
    public array $list = ['a' => 1];
    public ?Box $next = null;
}

final class Loud
{
    public function __construct(private string $name) {}
    public function __destruct() { echo "($this->name)"; }
}

function show(mixed $value): mixed { echo json_encode($value), "\n"; return $value; }

function single($k) { unset($w[$k]); return $k; }
function named($k) { unset($w['a']); return [$k, isset($w)]; }
function deep($k) { unset($w[$k][1]['b']); return $k; }
function property($k) { unset($w->list[$k]); unset($w->next); return $k; }
function turns($k) { foreach ([1, 2] as $x) { unset($w[$x]); } return $k; }
function counted($k) { $n = 0; for ($i = 0; $i < 300; $i++) { $n += $i; if ($i > 297) { unset($w[$i]); } } return $n + $k; }
function caught($k) { try { unset($w[$k]); } catch (Error $e) { return 'caught'; } finally { unset($w['f']); } return $k; }
function assigned($k) { unset($w[$k]); $w[$k] = 1; unset($w[$k]); $w[] = 2; return $w; }
function sometimes($k) { if ($k > 1) { $w = [$k => 1, 9 => 2]; } unset($w[$k]); return $w ?? 'none'; }

// Another array can have taken the place of the released one.

function reused($k) { $w = [$k, [1]]; show($w); unset($w); $other = [$k, 2, 3]; unset($w[0]); return $other; }
function again($k) { $w = [$k]; for ($i = 0; $i < 3; $i++) { unset($w); $other = [$k, $i]; unset($w[1]); show($other); } return isset($w); }
function parameter($w, $k) { unset($w); $other = [$k, 5, 6]; unset($w[1]); return $other; }
function looped(array $w, $k) { unset($w); foreach ([1, 2] as $x) { $other = [$k, $x]; unset($w[1]); show($other); if (isset($w)) { echo 'set'; } } return $k; }
function whole(int $w, $k) { unset($w); $list = []; for ($i = 0; $i < 2; $i++) { unset($w[$i]); $list[] = $w ?? $k; } return $list; }
function loud($k) { $w = [new Loud("first$k")]; unset($w); echo '|'; unset($w[0]); $w[] = new Loud("second$k"); unset($w[0]); return $w; }

// The other ways to a variable's place, for comparison.
function others($k) { $w[$k] = 1; $v['x']['y'] = 2; $u[] = $k; $t ??= 3; return [$w, $v, $u, $t, isset($s[$k]), $s[$k] ?? 'd']; }
function nulls($k) { $w = null; unset($w[$k]); $v = []; unset($v[$k]); return [$w, $v]; }
function shared($k) { $f = function () use (&$w) { return $w; }; unset($w[$k]); $w = [$k, 1]; unset($w[0]); return $f(); }

// A null test warns, and `??`, `isset()` and `empty()` do not. The variable has no value after them either.
function tested($k) { if ($k > 1) { $w = null; } return [$w === null ? 'null' : 'set', $w ?? 'd', isset($w) ? 1 : $w, empty($w) ? $w : 2]; }
function filled($k) { if ($k > 1) { $w = $k; } return [null !== $w ? 'set' : 'null', $w ?? 'd', isset($w) ? $w : 0, !empty($w) ? $w : 2]; }

for ($round = 0; $round < 3; $round++) {
    foreach (['single', 'named', 'deep', 'property', 'turns', 'counted', 'caught', 'assigned', 'sometimes', 'reused', 'again', 'loud', 'others', 'nulls', 'shared', 'tested', 'filled'] as $function) {
        echo $function, ' ';
        show($function($round));
    }
    show(parameter([1, 2, 3], $round));
    show(looped([1, 2, 3], $round));
    show(whole(7, $round));
}
