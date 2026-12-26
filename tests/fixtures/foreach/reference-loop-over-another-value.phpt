--TEST--
A foreach by reference goes on in what the variable gets
--FILE--
<?php
set_error_handler(function ($n, $m) { echo "[$m] "; return true; });
class P { public $a = 1; public $b = 2; public $c = 3; public $d = 4; }
function r($n, $o, $f) { $s = []; $i = 0; foreach ($o as $k => &$v) { $s[] = "$k=$v"; if (++$i > 20) break; $f($o, $k, $i); } unset($v); echo $n, ': ', implode(' ', $s), "\n"; }
r('plain', new P, fn() => 0);
r('unset next', new P, function ($o, $k, $i) { if ($i == 1) unset($o->b); });
r('add', new P, function ($o, $k, $i) { if ($i == 1) $o->z = 9; });
r('unset and add', new P, function ($o, $k, $i) { if ($i == 2) { unset($o->c); $o->c = 7; } });
r('other object', new P, function (&$o, $k, $i) { if ($i == 2) { $o = new P; $o->a = 'n'; } });
r('object to array', new P, function (&$o, $k, $i) { if ($i == 2) $o = [5, 6, 7]; });
r('array to object', [5, 6, 7], function (&$o, $k, $i) { if ($i == 2) $o = new P; });
r('scalar', [5, 6, 7], function (&$o, $k, $i) { if ($i == 2) $o = 3; });
$o = new P; $i = 0; $s = [];
foreach ($o as $k => &$v) { $s[] = $v; if (++$i == 2) { $o = new P; } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$o = new P; $i = 0; $s = [];
foreach ($o as $k => &$v) { $s[] = $v; if (++$i == 2) { $q = $o; $o = $q; } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [1, 2, 3, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $a = null; $a = [7, 8, 9]; } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [1, 2, 3, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $a += [9 => 9]; } if ($i == 3) { $a = $a + [10 => 10]; } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [3, 1, 2, 5, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == 2) { usort($a, fn($x, $y) => $y <=> $x); } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [3, 1, 2, 5, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == 2) { uasort($a, fn($x, $y) => $y <=> $x); } if ($i == 3) { ksort($a); } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [3, 1, 2, 5, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == 2) { array_multisort($a); } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
mt_srand(3); $a = [3, 1, 2, 5, 4]; $i = 0; $s = [];
foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == 2) { shuffle($a); } if ($i > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = ['x' => [1, 2, 3], 'y' => 1]; $s = [];
foreach ($a['x'] as $k => &$v) { $s[] = $v; if ($k == 1) { $b = $a; $a['x'][] = 4; $a['q'] = 1; } if ($k == 2) { $a['x'] = [8, 9]; } if (count($s) > 20) break; } unset($v); echo implode(' ', $s), "\n";
$a = [1, 2, 3, 4]; $s = [];
foreach ($a as $k => &$v) { $s[] = $v; if ($k == 1) { array_walk($a, function (&$x) { $x *= 10; }); } } unset($v); echo implode(' ', $s), "\n";
// With holes closed between a copy and its return.
$a = range(0, 19); $s = [];
foreach ($a as $k => &$v) { $s[] = $v; if ($k == 12) { $b = $a; for ($j = 0; $j < 12; $j++) unset($b[$j]); $b[] = 'x'; $c = $b; $c[] = 'y'; $a = $c; } } unset($v); echo implode(' ', $s), "\n";
$a = range(0, 19); $s = [];
foreach ($a as $k => &$v) { $s[] = $v; if ($k == 12) { for ($j = 0; $j < 12; $j++) unset($a[$j]); $a[] = 'x'; rsort($a); } } unset($v); echo implode(' ', $s), "\n";
--EXPECT--
plain: a=1 b=2 c=3 d=4
unset next: a=1 c=3 d=4
[Creation of dynamic property P::$z is deprecated] add: a=1 b=2 c=3 d=4 z=9
unset and add: a=1 b=2 c=7 d=4
other object: a=1 b=2 a=n b=2 c=3 d=4
object to array: a=1 b=2 0=5 1=6 2=7
array to object: 0=5 1=6 a=1 b=2 c=3 d=4
[foreach() argument must be of type array|object, int given] scalar: 0=5 1=6
1 2 1 2 3 4
1 2 3 4
1 2 7 8 9
1 2 3 4 9 10
0=3 1=1 2=3 3=2 4=1
0=3 1=1 0=3 3=5 4=4
0=3 1=1 2=3 3=4 4=5
0=3 1=1 2=4 3=3 4=1
1 2 3 8 9 4 8 9 4 8 9 4 8 9 4 8 9 4 8 9 4
1 2 30 40
0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 x y
0 1 2 3 4 5 6 7 8 9 10 11 12 19 18 17 16 15 14 13 12
