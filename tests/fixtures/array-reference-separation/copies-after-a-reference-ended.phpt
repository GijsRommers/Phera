--TEST--
Copies of an array after the references to its elements ended
--FILE--
<?php
// Every construct that makes a reference to an element and ends it: a copy of the
// array made after that shares nothing with it.
class O { public $p; public static $t; public $q; public array $ty = [1, [2, 3], 'k' => 4];
  function &el($k) { return $this->p[$k]; } function __construct($a = null) { $this->p = $a; } }
function &pick(array &$a, $k) { return $a[$k]; }
function touch1(&$x) { } function touch2(&...$x) { } function touch3(&$x) { throw new Exception; }
function &ident(&$x) { return $x; }
function &gen(array &$a) { foreach ($a as $k => &$v) yield $k => $v; }
function a() { return [1, [2, 3], 'k' => 4]; }
function put(&$c) { $c[0] = 'w'; $c['k'] = 'w'; $c[1][0] = 'w'; }
function m1() { $a = a(); $x = &$a[0]; $y = &$a[1]; unset($x, $y); $c = $a; put($c); return [$a, $c]; }
function m2() { $a = a(); $x = &$a[0]; $x = &$a[1]; $x = &$a['k']; $z = 1; $x = &$z; $c = $a; put($c); return [$a, $c]; }
function m3() { $a = a(); [&$x, &$y] = $a; unset($x, $y); $c = $a; put($c); return [$a, $c]; }
function m4() { $a = a(); [1 => [&$x]] = $a; unset($x); $c = $a; put($c); return [$a, $c]; }
function m5() { $a = a(); [0 => &$x, 'k' => &$x] = $a; unset($x); $c = $a; put($c); return [$a, $c]; }
function m6() { $a = [a(), a()]; foreach ($a as [&$x, &$y]) { } unset($x, $y); $c = $a; put($c[0]); put($c[1]); return [$a, $c]; }
function m7() { $a = a(); touch1($a[0]); touch1($a[1]); touch2($a['k'], $a[1][0]); $c = $a; put($c); return [$a, $c]; }
function m8() { $a = a(); try { touch3($a[0]); } catch (Exception) { } $c = $a; put($c); return [$a, $c]; }
function m9() { $a = a(); foreach (gen($a) as &$v) { } unset($v); $c = $a; put($c); return [$a, $c]; }
function m10() { $a = a(); foreach (gen($a) as $v) { } unset($v); $c = $a; put($c); return [$a, $c]; }
function m11() { $a = a(); $x = &pick($a, 0); $y = &pick($a, 'k'); unset($x, $y); $c = $a; put($c); return [$a, $c]; }
function m12() { $a = a(); pick($a, 0); pick($a, 1); $c = $a; put($c); return [$a, $c]; }
function m13() { $a = a(); $o = new O; $o->q = &$a[0]; $o->q = &$a[1]; $o->q = &$a['k']; unset($o->q); $c = $a; put($c); return [$a, $c]; }
function m14() { $a = a(); $o = new O; $o->q = &$a[0]; $o = null; $c = $a; put($c); return [$a, $c]; }
function m15() { $a = a(); $b = ['x' => &$a[0], 'y' => &$a['k'], &$a[1]]; unset($b); $c = $a; put($c); return [$a, $c]; }
function m16() { $a = a(); $b = []; $b['x'] = &$a[0]; $b[] = &$a['k']; $b[] = &$a[1]; $b = null; $c = $a; put($c); return [$a, $c]; }
function m17() { $a = a(); $b['x']['y'] = &$a[0]; unset($b['x']['y']); $c = $a; put($c); return [$a, $c]; }
function m18() { $a = a(); $f = function () use (&$a) { $x = &$a[0]; $y = &$a['k']; }; $f(); $c = $a; put($c); return [$a, $c]; }
function m19() { $a = a(); $x = &$a[0]; $f = function () use (&$x) { }; unset($x, $f); $c = $a; put($c); return [$a, $c]; }
function m20() { O::$t = a(); $x = &O::$t[0]; $y = &O::$t[1]; unset($x, $y); $c = O::$t; put($c); return [O::$t, $c]; }
function m21() { $o = new O(a()); $x = &$o->p[0]; $y = &$o->p['k']; unset($x, $y); $c = $o->p; put($c); return [$o->p, $c]; }
function m22() { $o = new O(a()); $x = &$o->el(0); $y = &$o->el('k'); unset($x, $y); $o->el(1); $c = $o->p; put($c); return [$o->p, $c]; }
function m23() { $o = new O(a()); [&$x, &$y] = $o->p; unset($x, $y); $c = $o->p; put($c); return [$o->p, $c]; }
function m24() { $o = new O; $x = &$o->ty[0]; $y = &$o->ty[1]; unset($x, $y); $c = $o->ty; put($c); return [$o->ty, $c]; }
function m25() { $o = new O(a()); $x = &$o->p; unset($x); $q = clone $o; put($q->p); return [$o->p, $q->p]; }
function m26() { $o = new O(a()); $x = &$o->p[0]; unset($x); $q = clone $o; put($q->p); return [$o->p, $q->p]; }
function m27() { static $a; $a = a(); $x = &$a[0]; unset($x); $c = $a; put($c); return [$a, $c]; }
function m28() { global $ga; $ga = a(); $x = &$ga[0]; unset($x); $c = $ga; put($c); $d = $GLOBALS['ga']; put($d); return [$ga, $c, $d]; }
function m29() { $a = a(); $a[2] = &$a[0]; unset($a[2]); $c = $a; put($c); return [$a, $c]; }
function m30() { $a = a(); $a[2] = &$a[0]; $b = $a; unset($a[2]); $c = $a; put($c); return [$a, $b, $c]; }
function m31() { $a = a(); foreach ($a as $k => &$v) { if ($k === 1) { foreach ($v as &$w) { } unset($w); } } unset($v); $c = $a; put($c); return [$a, $c]; }
function m32() { $a = a(); foreach ($a as &$v) { if ($v === 4) break; } $v = &$z; $c = $a; put($c); return [$a, $c]; }
function m33() { $a = a(); foreach ($a as &$v) { continue; } $v = null; $z = 1; $v = &$z; $c = $a; put($c); return [$a, $c]; }
function m34() { $a = a(); $n = 'x'; $$n = &$a[0]; unset($$n); $c = $a; put($c); return [$a, $c]; }
function m35() { $a = a(); array_walk($a, function (&$v) { }); $c = $a; put($c); return [$a, $c]; }
function m36() { $a = a(); array_walk_recursive($a, function (&$v) { }); $c = $a; put($c); return [$a, $c]; }
function m37() { $a = a(); preg_match('/a/', 'a', $a[0]); $c = $a; put($c); return [$a, $c]; }
function m38() { $a = a(); sort($a[1]); $c = $a; put($c); return [$a, $c]; }
function m39() { $a = a(); call_user_func_array('touch1', [&$a[0]]); $c = $a; put($c); return [$a, $c]; }
function m40() { $a = a(); touch2(...$a); $c = $a; put($c); return [$a, $c]; }
function m41() { $a = a(); $x = &ident($a[0]); unset($x); ident($a['k']); $c = $a; put($c); return [$a, $c]; }
function m42() { $a = a(); $g = (function () use (&$a) { $x = &$a[0]; yield 1; $y = &$a[1]; yield 2; })(); foreach ($g as $_) { } unset($g); $c = $a; put($c); return [$a, $c]; }
function m43() { $a = a(); $g = (function () use (&$a) { $x = &$a[0]; yield 1; })(); $g->current(); unset($g); $c = $a; put($c); return [$a, $c]; }
function m44() { $a = a(); $f = new Fiber(function () use (&$a) { $x = &$a[0]; Fiber::suspend(); }); $f->start(); $f->resume(); unset($f); $c = $a; put($c); return [$a, $c]; }
function m45() { $a = a(); $f = fn() => $a; $x = &$a[0]; unset($x); $c = $f(); $d = $a; put($c); put($d); return [$a, $c, $d]; }
function m46() { $a = a(); $a[5] ??= 1; $x = &$a[5]; $x .= 'y'; unset($x); $c = $a; $c[5] = 'w'; put($c); return [$a, $c]; }
function m47() { $a = a(); $l = [&$a[0], 1, 'k' => &$a['k']]; [0 => &$x, 'k' => &$y] = $l; unset($x, $y, $l); $c = $a; put($c); return [$a, $c]; }
function m48() { $a = a(); if ($r = (function () use (&$a) { return [&$a[0], &$a[1]]; })()) { unset($r[0]); } unset($r); $c = $a; put($c); return [$a, $c]; }
function m49() { $a = a(); $x = &$a[1][0]; $y = &$a[1]; unset($x, $y); $c = $a; put($c); $c[1][1] = 'v'; return [$a, $c]; }
function m50() { $a = a(); $o = new ArrayObject($a); foreach ($o as $k => &$v) { } return [1]; }
function m51() { $a = a(); extract($a, EXTR_REFS | EXTR_PREFIX_ALL, 'e'); unset($e_0, $e_1, $e_k); $c = $a; put($c); return [$a, $c]; }
function m52() { $a = a(); foreach ([1, 2] as $_) { $x = &$a[0]; try { if ($_ == 2) return [$a, put2($a)]; } finally { unset($x); } } }
function put2($c) { put($c); return $c; }
function m53() { $a = a(); $x = &$a[0]; $a[0] = 5; unset($x); $c = [$a, $a]; put($c[0]); return [$a, $c]; }
function m54() { $a = a(); $x = &$a[0]; unset($x); return [$a, put2($a), (function ($c) { put($c); return $c; })($a), $a]; }
function m55() { $a = a(); $x = &$a[0]; unset($x); $s = serialize($a); $c = [...$a, ...[9]]; put($c); $d = $a + [7 => 1]; put($d); $o = (object) $a; $o->k = 'w'; return [$a, $c, $d, $o, $s === serialize($a)]; }
function m56() { $a = a(); [$x, [&$y]] = $a; unset($y); $c = $a; put($c); return [$a, $c]; }
function m57() { $a = a(); $o = new O; [&$o->q, &$o->p[3]] = $a; unset($o->q, $o->p); $c = $a; put($c); return [$a, $c]; }
function m58() { $a = a(); $r = ([&$x] = $a); unset($x, $r); $c = $a; put($c); return [$a, $c]; }
function m59() { $a = a(); if ([&$x] = $a) { unset($x); $c = $a; put($c); } return [$a, $c]; }
function m60() { $a = a(); $b = [1]; $b[0] = $x = &$a[0]; $o = new O; $o->q = $o->p = &$a['k']; unset($x, $o); $c = $a; put($c); return [$a, $c, $b]; }
$last = [];
for ($i = 0; $i < 60; $i++) for ($n = 1; $n <= 60; $n++) {
    try { $r = json_encode("m$n"()); } catch (Throwable $e) { $r = get_class($e) . $e->getMessage(); }
    if (($last[$n] ?? null) !== $r) { echo "m$n $i $r\n"; $last[$n] = $r; }
}
--EXPECT--
m1 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m2 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m3 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m4 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m5 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m6 0 [[{"0":1,"1":[2,3],"k":4},{"0":1,"1":[2,3],"k":4}],[{"0":"w","1":["w",3],"k":"w"},{"0":"w","1":["w",3],"k":"w"}]]
m7 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m8 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m9 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m10 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m11 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m12 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m13 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m14 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m15 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m16 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m17 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m18 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m19 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m20 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m21 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m22 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m23 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m24 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m25 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m26 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m27 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m28 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"},{"0":"w","1":["w",3],"k":"w"}]
m29 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m30 0 [{"0":"w","1":[2,3],"k":4},{"0":"w","1":[2,3],"k":4,"2":"w"},{"0":"w","1":["w",3],"k":"w"}]
m31 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m32 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m33 0 [{"0":1,"1":[2,3],"k":null},{"0":"w","1":["w",3],"k":"w"}]
m34 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m35 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m36 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m37 0 [{"0":["a"],"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m38 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m39 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m40 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m41 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m42 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m43 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m44 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m45 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"},{"0":"w","1":["w",3],"k":"w"}]
m46 0 [{"0":1,"1":[2,3],"k":4,"5":"1y"},{"0":"w","1":["w",3],"k":"w","5":"w"}]
m47 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m48 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m49 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w","v"],"k":"w"}]
m50 0 [1]
m51 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m52 0 [{"0":"w","1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m53 0 [{"0":5,"1":[2,3],"k":4},[{"0":"w","1":["w",3],"k":"w"},{"0":5,"1":[2,3],"k":4}]]
m54 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"},{"0":"w","1":["w",3],"k":"w"},{"0":1,"1":[2,3],"k":4}]
m55 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w","2":9},{"0":"w","1":["w",3],"k":"w","7":1},{"0":1,"1":[2,3],"k":"w"},true]
m56 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m57 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m58 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m59 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"}]
m60 0 [{"0":1,"1":[2,3],"k":4},{"0":"w","1":["w",3],"k":"w"},[1]]
