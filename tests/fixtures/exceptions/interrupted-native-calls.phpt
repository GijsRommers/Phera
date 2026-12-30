--TEST--
The arguments of an interrupted built-in call go first, unless PHP compiles it to an instruction
--FILE--
<?php
class D { function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; } }
function bad() { throw new Exception; } function two($a, $b) {}
function n1() { $v = [new D(0), max(new D(1), bad())]; }
function n2() { $v = [new D(0), max(1, new D(1), bad())]; }
function n3() { $v = [new D(0), min(new D(1), new D(2), bad())]; }
function n4() { $v = [new D(0), in_array(new D(1), [], bad())]; }
function n5() { $v = [new D(0), substr(new D(1), 1, bad())]; }
function n6() { $v = [new D(0), explode(new D(1), bad())]; }
function n7() { $v = [new D(0), array_merge([new D(1)], bad())]; }
function n8() { $v = [new D(0), count([new D(1)], bad())]; }
function n9() { $v = [new D(0), two(new D(1), max(1, new D(2), bad()))]; }
function n10() { $v = [new D(0), max(1, new D(1), two(new D(2), bad()))]; }
function n11() { $v = [new D(0), max(new D(1), max(1, new D(2), max(new D(3), bad())))]; }
for ($i = 1; $i <= 11; $i++) { echo $i, ': '; try { ('n' . $i)(); } catch (Exception $e) { unset($e); } echo "\n"; }
--EXPECT--
1: ~0 ~1 
2: ~1 ~0 
3: ~1 ~2 ~0 
4: ~0 ~1 
5: ~0 ~1 
6: ~1 ~0 
7: ~1 ~0 
8: ~1 ~0 
9: ~2 ~1 ~0 
10: ~2 ~1 ~0 
11: ~2 ~0 ~1 ~3 
