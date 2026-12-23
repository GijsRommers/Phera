<?php
// Variables that hold a reference: shared with a caller, or left over from a by-reference call.
function add(array &$list, mixed $value): int { $list[] = $value; unset($list[count($list) - 2]); $list = $list; return count($list); }
function any(&$x) { $x[] = 1; $n = count($x); $t = is_array($x) . gettype($x); $x = [$n, $t, ...$x]; return $x[0]; }
function text(string &$s, int $n) { $s .= $n; $s = $s . '-'; $l = strlen($s); $s = 'lit'; $before = $s; $s = "$before$l"; return $s; }
function number(&$n) { $n++; ++$n; $n += 2; $n = $n * 2; $m = $n; $n--; return $m - $n; }
function nullable(?array &$x) { $x[] = 1; return $x; }
function classy(Countable&Traversable &$x) { return count($x); }
function floats(float &$f) { return $f; }
class Typed { public int $n = 1; public ?string $s = 'a'; public array $l = [1]; public int|float $either = 1; }
class Loud { public function __construct(public $name) {} public function __destruct() { echo "bye {$this->name}\n"; } }
function attempt(callable $do) { try { echo json_encode($do()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; } }
function run($i) {
    $l = [1, 2];
    $copy = $l;
    echo add($l, $i), any($l), json_encode([$l, $copy]), "\n";
    $s = 'x'; text($s, $i); echo $s, "\n";
    $n = $i; echo number($n), $n, "\n";
    // Left over from a call: plain again.
    $p = [3, 1, 2]; array_pop($p); $p[] = 5; $q = $p; $q[] = 6; sort($p); echo count($p), json_encode([$p, $q]), "\n";
    end($p); echo key($p), current($p); reset($p); foreach ($p as $k => $v) { echo $k, $v; $p[] = 1; } echo count($p), "\n";
    $r = &$p; unset($r); $p = 'plain'; $p .= '!'; echo strlen($p), $p, "\n";
    $r = &$p; $z = [$p, &$p]; unset($p); $r = 4; var_dump($z); unset($r); $w = $z; $w[1] = 9; var_dump($z[1]);
    $u = null; nullable($u); $v = nullable($fresh); echo json_encode([$u, $fresh, $v]), "\n";
    $chain = ['a' => ['b' => [1]]]; $inner = &$chain['a']['b']; $inner[] = 2; $all = $chain; unset($inner); $chain['a']['b'][] = 3; echo json_encode([$all, $chain]), count($all['a']['b']), $all['a']['b'][1], "\n";
    array_push($chain['a']['b'], 'x', 'y'); array_unshift($chain['a']['b'], 'first', $i); echo json_encode($chain), "\n";
    array_push($chain['a']['b']); $e = []; array_push($e, ...[1, 2], ...[3]); echo json_encode([$chain, $e]), "\n";
    // Errors of a declared parameter type come before anything changes.
    $str = 'text'; attempt(function () use (&$str) { return add($str, 1); });
    attempt(function () { return add($nothing, 1); });
    $f = 3; echo gettype(floats($f)), gettype($f), "\n";
    $a = new ArrayObject([1, 2]); echo classy($a), "\n";
    $x = 5; attempt(function () use (&$x) { return classy($x); });
    // A typed property's reference checks every write.
    $t = new Typed; $rn = &$t->n; $rn = '7'; var_dump($t->n); attempt(function () use (&$rn) { $rn = 'no'; }); $rn = $i; $rn++; $rn .= '1'; var_dump($t->n); unset($rn); attempt(function () use ($t) { $t->n = 'no'; });
    $rs = &$t->s; $rs = 5; $rs = null; var_dump($t->s); $rl = &$t->l; $rl[] = 2; attempt(function () use (&$rl) { $rl = 1; }); $rl = [$i]; echo json_encode($t), "\n";
    $re = &$t->either; $re = '1.5'; var_dump($re); $re = &$other; $t->either = 2; var_dump((array) $t); $c = clone $t; $c->either = 3; echo $t->either, "\n";
    // Destructors run when the variable lets go of its value.
    $o = new Loud("a$i"); $ro = &$o; $ro = new Loud("b$i"); echo "replaced\n"; $ro = null; echo "nulled\n"; $ro = [new Loud("c$i")]; unset($ro); $o = 1; echo "gone\n";
    $keep = [new Loud("d$i"), new Loud("e$i")]; $rk = &$keep; array_shift($rk); echo "shifted\n"; $rk = 'x'; echo "end\n";
}
function operate($i) {
    $a = 'x'; $b = &$a; $a .= $b; $b .= $a . $i; $a .= "$b"; echo $a, strlen($b), "\n";
    $n = 5; $m = &$n; $n += $m; $m -= 1; $n *= $m; $m %= 7; $n <<= 1; $m **= 2; $n /= 4; $m ??= 9; echo $n, gettype($m), "\n";
    $c = PHP_INT_MAX; $d = &$c; $d++; var_dump($c); $d = null; $d++; $d--; var_dump($c); $d = null; $d--; var_dump($c); $d = 'az'; $d++; var_dump($c); $d = 1.5; ++$d; --$d; $d--; var_dump($c);
    $l = [1]; $k = &$l; $l += [5, 6]; $k += $l; $k += ['q' => $k]; echo json_encode($l), "\n";
    $t = $i; $u = &$t; if ($t) echo 'yes'; else echo 'no'; if (!$u) echo 'none'; while ($u) { $u--; echo '.'; } echo $t ? 'T' : 'F', $u && 1 ? 'T' : 'F', $u || $t ? 'T' : 'F', $u ?: 'elvis', "\n";
    $s = 'abc'; $r = &$s; echo $r[1], $s[0], "$r", -(int) $r, !$s ? 1 : 2, $s <=> $r, $r === $s ? 'same' : 'other', "\n";
    try { $s = []; $r += 1; } catch (TypeError $e) { echo $e->getMessage(), json_encode($s), "\n"; }
    try { $s = 'abc'; $r *= 2; } catch (TypeError $e) { echo $e->getMessage(), json_encode($s), "\n"; }
    $s = '5 apples'; $r += 1; var_dump($s);
    $s = [1]; $r .= 'z'; var_dump($s);
    $st = new class { public function __toString() { return $GLOBALS['peek']; } }; $GLOBALS['peek'] = 'str'; $s = 'a'; $r .= $st; $r = $r . $st; echo $s, "\n";
}
for ($i = 0; $i < 3; $i++) { run($i); operate($i); }
$alive = new Loud('alive'); for ($i = 0; $i < 2; $i++) { run($i); operate($i); } $alive = null;
function scoped() { $a = [1]; $b = &$a; unset($b); $a[] = 2; $names = get_defined_vars(); $names['a'][] = 3; echo json_encode([$a, $names]), "\n"; extract(['a' => [9]], EXTR_REFS); $a[] = 1; $n = 'a'; $$n = [4]; $$n[] = 5; unset($$n); var_dump(isset($a)); }
scoped(); scoped();
function globals() { global $shared; $shared[] = 1; $shared = [...$shared, count($shared)]; $x = $GLOBALS['shared']; unset($shared); $shared = 'local'; return $x; }
$shared = []; for ($i = 0; $i < 3; $i++) echo json_encode(globals()), count($shared), "\n";
function statics($v) { static $kept = []; $kept[] = $v; $last = &$kept[count($kept) - 1]; $last = [$last]; $kept = array_slice($kept, -2); return $kept; }
for ($i = 0; $i < 4; $i++) echo json_encode(statics($i)), "\n";
$f = function ($v) use (&$shared) { $shared[] = $v; $n = count($shared); $shared = [$n]; return $n; };
echo $f(1), $f(2), json_encode($shared), "\n";
function gen(array &$l) { foreach ($l as $k => $v) { $l[] = $v; yield $k => count($l); $l = [$v]; } }
$g = [1, 2]; foreach (gen($g) as $k => $v) echo $k, $v, json_encode($g), "\n";
// Arrays and objects that contain themselves: a path can lead to the same reference twice.
class Knot { public $q; public $p = ['x' => 1, 'y' => 2]; public static $s = [1, 'x' => [2]]; }
function show_one_line($v) { ob_start(); var_dump($v); echo preg_replace('/\s+/', ' ', ob_get_clean()), "\n"; }
function unset_inside() { $b = [1, 'x' => [2]]; $b[0] = &$b; unset($b[0][0]['x']); var_dump(count($b)); show_one_line($b); }
function write_inside() { $b = [1, 'x' => [2]]; $b[0] = &$b; $b[0][0]['y'] = 5; $b[0][0][0][] = 6; $b[0][0]['x'][] = 7; echo count($b), "\n"; show_one_line($b); }
function operate_inside() { $b = [1, 'x' => [2]]; $b[0] = &$b; $b[0][0]['x'][0] += 5; $b[0][0]['x'][0]++; $b[0]['x'][0] .= 'z'; show_one_line($b); $b[0][0] += [7 => 1]; show_one_line($b); }
function loop_inside() { $b = [1, 'x' => [2, 3]]; $b[0] = &$b; foreach ($b[0][0]['x'] as &$v) $v++; unset($v); foreach ($b as $k => &$w) { if ($k === 'x') $w[] = 9; } unset($w); show_one_line($b); }
function add_to(&$x) { $x[] = 'add'; }
function pass_inside() { $b = [1, 'x' => [2]]; $b[0] = &$b; add_to($b[0][0]['x']); add_to($b[0][0]); array_push($b[0][0]['x'], 4); array_pop($b[0]); show_one_line($b); $r = &$b[0][0]['n']; $r = 1; unset($r); show_one_line($b); }
function static_inside() { Knot::$s[0] = &Knot::$s; unset(Knot::$s[0][0]['x']); Knot::$s[0][0]['y'] = 1; Knot::$s[0][] = 2; show_one_line(Knot::$s); }
function object_inside() { $o = new Knot; $o->q = $o; unset($o->q->q->p['x']); $o->q->q->q->p['z'] = 3; $o->q->q->p[] = 4; $o->q->q->q->p['y']++; show_one_line($o->p); $o->p['c'] = &$o->p; unset($o->q->p['c']['c']['y']); show_one_line($o->p); }
function copy_inside() { $a = ['k' => null]; $a['k'] = ['z' => 1]; $a['k']['up'] = &$a; $c = $a; $c['k']['up']['k']['w'] = 1; unset($c['k']['up']['k']['z']); show_one_line($a); show_one_line($c); }
unset_inside(); write_inside(); operate_inside(); loop_inside(); pass_inside(); static_inside(); object_inside(); copy_inside();
