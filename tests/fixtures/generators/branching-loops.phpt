--TEST--
Generator loops with branches exchange the same values as straight ones
--FILE--
<?php
class D { function __construct(public $n) {} function __destruct() { echo "d{$this->n} "; } }
function acc() { $s = 0; while (true) { $x = yield $s; if ($x === null) return $s; $s += $x; } }
$g = acc(); $g->current(); for ($i = 1; $i < 9; $i++) $g->send($i); $g->next(); var_dump($g->getReturn(), $g->valid());
$g = acc(); $g->current(); foreach ([1, 2, 1.5, 3, '4', null, 7] as $v) { var_dump($g->send($v)); }
function skip($n) { for ($i = 0; $i < $n; $i++) { if ($i % 3 == 0) continue; yield $i; } }
$t = 0; foreach (skip(50) as $k => $v) { if ($v == 10) continue; if ($v > 40) break; $t += $k * $v; } var_dump($t, $v);
function log2($n) { $r = 1; while ($r) { $x = yield $r; if ($x % 5 == 4) { echo "[$x]"; } else { $r = $r + $x; } if ($r > $n) return 'over'; } }
$g = log2(200); $g->rewind(); for ($i = 0; $g->valid(); $i++) { $r = $g->send($i); if ($r === null) break; if ($r & 1) echo $r, ' '; } var_dump($i, $g->getReturn());
function swap() { $x = yield 1; while (true) { if ($x > 5) $x = yield -$x; else $x = yield $x * 2; } }
$g = swap(); $g->current(); for ($i = 0; $i < 12; $i++) { echo $g->send($i), ','; } echo "\n";
function objs() { $o = null; for ($i = 0;; $i++) { $x = yield $i; if ($x === 6) { $o = new D($x); } if ($x === 8) { $o = null; } } }
$g = objs(); $g->current(); for ($i = 0; $i < 12; $i++) { $r = $g->send($i); if ($r !== $i + 1) echo 'bad'; echo $r, ' '; } unset($g); echo "end\n";
function big() { $s = PHP_INT_MAX - 5; while (true) { $x = yield $s; if ($x === null) return; $s += $x; } }
$g = big(); $g->current(); for ($i = 1; $i < 5; $i++) var_dump($g->send($i));
$a = acc(); $b = acc(); $a->current(); $b->current(); $g = $a; for ($i = 1; $i < 9; $i++) { $g->send($i); if ($i == 4) $g = $b; } var_dump($a->current(), $b->current());
function un() { while (true) { $x = yield 1; if ($x > 2) unset($y); else $y = $x; if ($x == 3) echo @$y ?? 'none'; } }
$g = un(); $g->current(); for ($i = 0; $i < 6; $i++) $g->send($i); echo "\n";
function pre($n) { $i = 0; while ($i < $n) { $i++; $y = $i * 3; if ($y % 2) continue; if ($i == 40) { $i += 2; } $z = yield $y => $i; if ($z) $i += $z; } return $i; }
$g = pre(60); foreach ($g as $k => $v) { if ($v % 4 == 0) continue; if ($k > 100) continue; echo "$k=>$v "; } var_dump($g->getReturn());
$g = pre(90); $g->current(); for ($i = 0; $g->valid(); $i++) { $r = $g->send($i % 3); if ($i & 1) continue; echo $r ?? 'N', ' '; } var_dump($i, $g->getReturn());
function sparse() { for ($i = 1; $i < 100000; $i++) { if ($i % 9973) continue; yield $i; } }
foreach (sparse() as $k => $v) echo "$k:$v "; echo "\n";
function dbl() { for ($i = 0; $i < 5; $i++) { yield $i; if ($i == 2) continue; yield -$i; } }
foreach (dbl() as $v) { if ($v < 0) continue; echo $v, ' '; $l = $v; } $s = 0; foreach (dbl() as $v) { if ($v == 3) continue; $s = $s * 2 + $v; } var_dump($s);
--EXPECT--
int(36)
bool(false)
int(1)
int(3)
float(4.5)
float(7.5)
float(11.5)
NULL
NULL
int(9508)
int(41)
1 7 [4]7 25 33 [9]33 43 79 [14]79 127 145 [19]145 165 int(22)
string(4) "over"
0,2,4,6,8,10,-6,-7,-8,-9,-10,-11,
1 2 3 4 5 6 7 8 d6 9 10 11 12 end
int(9223372036854775803)
int(9223372036854775805)
float(9.223372036854776E+18)
float(9.223372036854776E+18)
int(10)
int(26)
none
6=>2 18=>6 30=>10 42=>14 54=>18 66=>22 78=>26 90=>30 int(60)
4 10 14 20 26 30 36 42 46 52 58 62 68 74 78 84 90 int(34)
int(90)
0:9973 1:19946 2:29919 3:39892 4:49865 5:59838 6:69811 7:79784 8:89757 9:99730 
0 0 1 2 3 4 int(24)
