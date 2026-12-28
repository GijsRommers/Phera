--TEST--
Copies of an array made while a loop by reference runs over it
--FILE--
<?php
// The reported bug, and copies made in a loop by reference, per way to hold the array.
function out($n, ...$v) { echo $n, ' ', json_encode($v), "\n"; }
function change($x, $k = 1) { $x[0] = 'c'; $x[$k] = 'c'; return $x; }
class O { public $p = [1, 2, 3]; public static $t = [1, 2, 3];
 function m1() { foreach ($this->p as &$v) { $b = $this->p; } unset($v); change($this->p); $c = $this->p; $c[2] = 5; out('m1', $this->p, $b, $c); }
 function m2() { foreach ($this->p as $k => &$v) { if ($k == 0) $b = $this->p; } unset($v); $this->p[0] = 7; out('m2', $this->p, $b); }
 function m3() { foreach (self::$t as $k => &$v) { $b = self::$t; } unset($v); $c = self::$t; $c[0] = $c[2] = 5; out('m3', self::$t, $b, $c); self::$t = [1, 2, 3]; }
 function m4() { foreach ($this->p as $k => &$v) { $b = $this->copy(); $v *= 2; } unset($v); $this->p[2] = 7; out('m4', $this->p, $b); }
 function copy() { return $this->p; } }
function h1() { $a = [1, 2, 3]; $f = null; foreach ($a as &$v) { $f = function () use ($a) { $a[2] = 5; return $a; }; } unset($v); out('h1', $f(), $a, $f(), $a); }
function h2() { $a = [1, 2, 3]; $k = []; foreach ($a as &$v) { $k[] = $a; } unset($v); $c = $k[2]; $c[2] = 5; $c[0] = 6; out('h2', $a, $k, $c); }
function h3() { $a = [1, 2, 3]; foreach ($a as &$v) { $b = [...$a]; $c = array_values($a); } unset($v); $b[2] = 5; $c[1] = 6; out('h3', $a, $b, $c); }
function h4() { $a = [[1, 2], [3, 4]]; foreach ($a as &$row) { foreach ($row as &$v) { $b = $a; $w = $row; } unset($v); } unset($row); $c = $a; $c[1][1] = 9; $c[0][0] = 8; out('h4', $a, $b, $c, $w); $w[1] = 7; out('h4', $a, $b, $c, $w); }
function h5() { static $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; } unset($v); $c = $a; $c[2] = 5; out('h5', $a, $b, $c); }
function h6(&$a) { foreach ($a as &$v) { $b = $a; } unset($v); $c = change($a, 2); out('h6', $a, $b, $c); }
function h7() { $a = [1, 2, 3]; $r = &$a[0]; $b = $a; unset($r); $c = $a; $c[0] = 5; out('h7', $a, $b, $c); $r = &$b[0]; $r = 6; out('h7', $a, $b, $c); }
function h8() { $a = ['x' => [1, 2]]; $r = &$a['x'][1]; $b = $a; unset($r); $b['x'][1] = 5; out('h8', $a, $b); $r = &$a['x']; $b = $a; unset($r); $b['x'][1] = 6; out('h8', $a, $b); }
function h9() { $a = [1, 2, 3]; foreach ($a as &$v) { if ($v == 3) { $b = $a; $v = 30; } } unset($v); $c = $b; $c[2] = 5; out('h9', $a, $b, $c); }
function ha() { $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; $a[] = 4; if (count($a) > 5) break; } unset($v); $c = $a; $c[0] = $c[1] = $c[2] = 5; out('ha', $a, $b, $c); }
function hb() { $a = [1, 2, 3]; $keep = []; foreach ($a as &$v) { $keep[] = &$v; $b = $a; } unset($v); $c = $a; $c[0] = 5; $keep[1] = 6; unset($keep); $c[2] = 7; out('hb', $a, $b, $c); }
function hc() { $a = [1, 2, 3]; $o = new stdClass; foreach ($a as &$o->v) { $b = $a; } unset($o->v); $c = $a; $c[0] = $c[2] = 5; out('hc', $a, $b, $c); }
function hd() { $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; try { throw new Exception; } catch (Exception) { continue; } } unset($v); $c = $a; $c[2] = 5; out('hd', $a, $b, $c); }
function he() { $a = [1, 2, 3]; foreach ($a as &$v) { yield $a; $b = $a; } unset($v); $c = $a; $c[2] = 5; out('he', $a, $b, $c); }
function hf() { global $g; $g = [1, 2, 3]; foreach ($g as &$v) { $b = $GLOBALS['g']; } unset($v); $c = $g; $c[2] = 5; out('hf', $g, $b, $c); }
function g1() { $a=[1,2,3]; foreach($a as &$v){ $b=$a; } $v=9; out('g1',$a,$b); $a[0]=7; out('g1',$a,$b); }
function g2() { $a=[1,2,3]; foreach($a as $k=>&$v){ if($k==0)$b=$a; if($k==1) $v=9; } out('g2',$a,$b); }
function g3() { $a=[1,2,3]; foreach($a as $k=>&$v){ if($k==0)$b=$a; $v*=10; } unset($v); out('g3',$a,$b); }
function g4() { $a=[1,2,3]; foreach($a as $k=>&$v){ if($k==1)$b=$a; } $v=9; unset($v); out('g4',$a,$b); }
function g5() { $a=[1,2,3]; foreach($a as $k=>&$v){ if($k==2)$b=$a; } unset($v); $c=$a; $c[2]=5; out('g5',$a,$b,$c); }
function g6() { $a=[1,2,3]; foreach($a as $k=>&$v){ if($k==2)$b=$a; } $a[]=4; unset($v); $c=$a; $c[2]=5; out('g6',$a,$b,$c); }
function g7() { $a=[1,2]; foreach($a as &$v){ $b=$a; foreach($a as &$w) { $c=$a; } } unset($v,$w); $d=$a; $d[0]=5; $d[1]=6; out('g7',$a,$b,$c,$d); }
function g8() { $a=[]; foreach($a as &$v){} $b=$a; $b[]=1; out('g8',$a,$b); }
function g9() { $a=['x'=>1,'y'=>2]; foreach($a as $k=>&$v){ $b=$a; if($k=='y') unset($a['x']); } unset($v); $c=$a; $c['y']=5; out('g9',$a,$b,$c); }
function g10() { $a=[1,2]; $b=$a; foreach($b as &$v){ $v++; $a=$b; } unset($v); $c=$b; $c[0]=0; $c[1]=0; out('g10',$a,$b,$c); }
class Z { public $n; function __construct($n) { $this->n = $n; } }
function f1() { $a = [new Z(1), new Z(2)]; foreach ($a as $k => &$v) { if ($k == 1) break; $b = $a; } unset($v); $c = $a; $c[0] = 5; echo gettype($a[0]), gettype($b[0]), gettype($c[0]), "\n"; }
function f2() { $a = [1, 2]; foreach ($a as &$v) { $b = $a; } unset($v); $c = $a; $c[0] = 5; $c[1] = 6; echo json_encode([$a, $b, $c]), "\n"; }
function f3() { $a = [1, 2]; foreach ($a as &$v) { $b = $a; if ($v == 2) break; } unset($v); $b = null; $c = $a; $c[0] = 5; $c[1] = 6; echo json_encode([$a, $b, $c]), "\n"; }
for ($i = 0; $i < 60; $i++) { ob_start(); $o = new O; $o->m1(); $o->m2(); $o->m3(); $o->m4(); h1(); h2(); h3(); h4(); h5(); $z = [1, 2, 3]; h6($z); h7(); h8(); h9(); ha(); hb(); hc(); hd(); foreach (he() as $_); hf(); foreach (range(1, 10) as $n) ("g$n")(); f1(); f2(); f3();
  $t = ob_get_clean(); if ($t !== ($last ?? null)) echo "round $i\n", $t; $last = $t; }
--EXPECT--
round 0
m1 [[1,2,3],[1,2,3],[1,2,5]]
m2 [[7,2,3],[1,2,3]]
m3 [[1,2,3],[1,2,3],[5,2,5]]
m4 [[14,4,7],[14,4,6]]
h1 [[1,2,5],[1,2,3],[1,2,5],[1,2,3]]
h2 [[1,2,3],[[1,2,3],[1,2,3],[1,2,3]],[6,2,5]]
h3 [[1,6,5],[1,6,5],[1,6,5]]
h4 [[[1,2],[3,4]],[[1,2],[3,4]],[[8,2],[3,9]],[3,4]]
h4 [[[1,2],[3,4]],[[1,2],[3,4]],[[8,2],[3,9]],[3,7]]
h5 [[1,2,3],[1,2,3],[1,2,5]]
h6 [[1,2,3],[1,2,3],["c",2,"c"]]
h7 [[1,2,3],[1,2,3],[5,2,3]]
h7 [[1,2,3],[6,2,3],[5,2,3]]
h8 [{"x":[1,2]},{"x":[1,5]}]
h8 [{"x":[1,2]},{"x":[1,6]}]
h9 [[1,2,30],[1,2,30],[1,2,5]]
ha [[1,2,5,4,4,4],[1,2,5,4,4],[5,5,5,4,4,4]]
hb [[5,6,7],[5,6,7],[5,6,7]]
hc [[1,2,3],[1,2,3],[5,2,5]]
hd [[1,2,3],[1,2,3],[1,2,5]]
he [[1,2,3],[1,2,3],[1,2,5]]
hf [[1,2,3],[1,2,3],[1,2,5]]
g1 [[1,2,9],[1,2,9]]
g1 [[7,2,9],[1,2,9]]
g2 [[1,9,3],[1,9,3]]
g3 [[10,20,30],[10,20,30]]
g4 [[1,2,9],[1,2,9]]
g5 [[1,2,3],[1,2,3],[1,2,5]]
g6 [[1,2,5,4],[1,2,5],[1,2,5,4]]
g7 [[1,6],[1,6],[1,6],[5,6]]
g8 [[],[1]]
g9 [{"y":5},{"x":1,"y":5},{"y":5}]
g10 [[2,3],[2,3],[0,0]]
objectobjectinteger
[[1,2],[1,2],[5,6]]
[[1,2],null,[5,6]]
