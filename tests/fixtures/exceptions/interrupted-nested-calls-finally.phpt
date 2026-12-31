--TEST--
Interrupted nested calls end before the finally block
--FILE--
<?php
class D { public $o; public $t; function __construct(public $n, $t = false) { $this->t = $t; } function __destruct() { echo '~', $this->n, ' '; if ($this->t) throw new Exception($this->n); } function with(...$a) { return $this; } function two($a = 0, $b = 0, $c = 0) { return $this; } static function st($a = 0, $b = 0) {} }
function bad($x = 0) { throw new Exception('q'); } function f(...$a) {} function two($a = 0, $b = 0, $c = 0) {} function mk($n) { return new D($n); } function typed(int $x, $y = 0) {} function byref(&$x, $y) {}
function s1() { $a = new D('a'); try { $x = [new D('t'), new D('t2'), bad()]; two(new D('z'), new D('z2'), 3); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s2() { $a = new D('a'); try { foreach ([new D('e'), new D('e2')] as $v) { two(new D('p'), bad()); } two(new D('z'), new D('z2'), new D('z3')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s3($c = true) { $a = new D('a'); try { two(new D('p'), $c ? f(new D('q'), bad()) : f(new D('r'), 1), two(new D('z'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s4($c = false) { $a = new D('a'); try { two(new D('p'), $c ? f(new D('q'), 1) : f(new D('r'), bad()), two(new D('z'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s5() { $a = new D('a'); try { f(new D('p'), two(new D('q'), f(new D('r'), two(new D('s'), bad())))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s6() { $a = new D('a'); try { two(new D('p'), new Nope(new D('q'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s7() { $a = new D('a'); try { two(new D('p'), f(new D('q'), new Nope(1))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s8() { $a = new D('a'); try { two(new D('p'), nope(new D('q'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s9() { $a = new D('a'); try { f(new D('p'), two(new D('q'), nope(1))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s10() { $a = new D('a'); try { two(new D('p'), typed('x', new D('q'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s11() { $a = new D('a'); try { two(mk('p'), two(mk('q'), mk('r'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s12() { $a = new D('a'); try { two(new D('p', true), two(new D('q', true), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s13() { $a = new D('a'); try { $s = 'x' . two(new D('p'), throw new Exception('q')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s14() { $a = new D('a'); try { two(new D('p'), match (true) { default => two(new D('q'), bad()) }); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s15() { $a = new D('a'); try { two(new D('p'), $u ?? two(new D('q'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s16() { $a = new D('a'); try { two([new D('p')], [[new D('q')], bad()]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s17() { $a = new D('a'); try { for ($i = 0; $i < 3; $i++) two(new D("p$i"), $i == 1 ? bad() : 0); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s18() { $a = new D('a'); try { while (two(new D('p'), bad())) { two(new D('z')); } } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s19() { $a = new D('a'); try { (new D('r'))->two(new D('p'), two(new D('q'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s20() { $a = new D('a'); try { two(new D('p'), (new D('r'))->two(new D('q'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s21() { $a = new D('a'); try { D::st(new D('p'), two(new D('q'), D::st(new D('r'), bad()))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s22() { $a = new D('a'); try { $o = new D('o'); two($o, $o = null, bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s23() { $a = new D('a'); try { $o = new D('o'); $o->two($o, two($o, $o = null, bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s24() { $a = new D('a'); try { return two(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s25() { $a = new D('a'); try { echo two(new D('p'), bad()), 'x'; } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s26() { $a = new D('a'); try { foreach (two(new D('p'), bad()) as $x) {} } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s27() { $a = new D('a'); try { foreach ([new D('e')] as $k => $v) foreach ([new D('i')] as $w) { $v = $w = 0; two(new D('p'), bad()); } } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s28() { $a = new D('a'); try { two(new D('p'), array_map(fn($x) => two(new D("q$x"), bad()), [1])); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s29() { $a = new D('a'); try { two(new D('p'), strlen(two(new D('q'), bad()))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s30() { $a = new D('a'); try { two(new D('p'), "s" . new D('q')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s31() { $a = new D('a'); try { two(new D('p'), clone new D('q'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s32() { $a = new D('a'); try { two(new D('p'), b: two(new D('q'), c: new D('r'), b: bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s33() { $a = new D('a'); try { $l = [new D('t'), two(new D('p'), [new D('t2'), two(new D('q'), [new D('t3'), bad()])])]; } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s34() { $a = new D('a'); try { two(new D('p'), new D('q') + 1); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s35() { $a = new D('a'); try { two(new D('p'), [new D('t'), (new D('q'))->nope()]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s36() { $a = new D('a'); try { two(new D('p'), [1, new D('k') => new D('v')]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s37() { $a = new D('a'); try { two(new D('p'), -(new D('q'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s38() { $a = new D('a'); try { two(new D('p'), [new D('z')]()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s39() { $a = new D('a'); try { f(new D('p'), new D('q') + new D('r')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s40() { $a = new D('a'); try { $x = [new D('t'), two(new D('p'), new D('q') . 'x')]; } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s41() { $a = new D('a'); try { two(new D('p'), [...new D('q')]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s42() { $a = new D('a'); try { two(new D('p'), (new D('q'))[1]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s43() { $a = new D('a'); try { two(new D('p'), throw new Exception('q')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s44() { $a = new D('a'); try { two(new D('p'), (string) new D('q')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s45() { $a = new D('a'); try { two(new D('p'), [new D('q')][new D('i')]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s46() { $a = new D('a'); try { f(new D('p'), new D('q'), "$a" . 1); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s47() { $a = new D('a'); try { two(new D('p'), (new D('q'))::NOPE); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function s48() { $a = new D('a'); try { two(new D('p'), strlen(new D('q'))); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; two(new D('w'), new D('w2')); }
function show($n, $f) { echo $n, ': '; try { $f(); echo 'none'; } catch (Throwable $e) { for (; $e; $e = $e->getPrevious()) echo '{', explode(', called in', $e->getMessage())[0], '} '; unset($e); } echo "\n"; }
for ($i = 1; $i <= 48; $i++) show("s$i", "s$i");
function x1() { $a = new D('a'); two(new D('p'), f(new D('q'), exit("bye\n"))); }
x1();
--EXPECT--
s1: ~t ~t2 [f1] [f2] ~a {q} 
s2: ~p ~e2 [f1] [f2] ~a ~e {q} 
s3: ~q ~p [f1] [f2] ~a {q} 
s4: ~r ~p [f1] [f2] ~a {q} 
s5: ~s ~r ~q ~p [f1] [f2] ~a {q} 
s6: ~p [f1] [f2] ~a {Class "Nope" not found} 
s7: ~q ~p [f1] [f2] ~a {Class "Nope" not found} 
s8: ~p [f1] [f2] ~a {Call to undefined function nope()} 
s9: ~q ~p [f1] [f2] ~a {Call to undefined function nope()} 
s10: ~p [f1] [f2] ~a {typed(): Argument #1 ($x) must be of type int, string given} ~q 
s11: ~q ~r ~p [f1] [f2] ~a {q} 
s12: ~q ~p [f1] [f2] ~a {p} {q} {q} 
s13: ~p [f1] [f2] ~a {q} 
s14: ~q ~p [f1] [f2] ~a {q} 
s15: ~q ~p [f1] [f2] ~a {q} 
s16: ~p ~q [f1] [f2] ~a {q} 
s17: ~p0 ~p1 [f1] [f2] ~a {q} 
s18: ~p [f1] [f2] ~a {q} 
s19: ~q ~p ~r [f1] [f2] ~a {q} 
s20: ~q ~r ~p [f1] [f2] ~a {q} 
s21: ~r ~q ~p [f1] [f2] ~a {q} 
s22: ~o [f1] [f2] ~a {q} 
s23: ~o [f1] [f2] ~a {q} 
s24: ~p [f1] [f2] ~a {q} 
s25: ~p [f1] [f2] ~a {q} 
s26: ~p [f1] [f2] ~a {q} 
s27: ~p ~e ~i [f1] [f2] ~a {q} 
s28: ~q1 ~p [f1] [f2] ~a {q} 
s29: ~q ~p [f1] [f2] ~a {q} 
s30: ~q ~p [f1] [f2] ~a {Object of class D could not be converted to string} 
s31: ~q ~p ~q [f1] [f2] ~a {q} 
s32: ~q ~r ~p [f1] [f2] ~a {q} 
s33: ~q ~p ~t ~t2 ~t3 [f1] [f2] ~a {q} 
s34: ~q ~p [f1] [f2] ~a {Unsupported operand types: D + int} 
s35: ~q ~p ~t [f1] [f2] ~a {Call to undefined method D::nope()} 
s36: ~v ~k ~p [f1] [f2] ~a {Cannot access offset of type D on array} 
s37: ~q ~p [f1] [f2] ~a {Unsupported operand types: D * int} 
s38: ~z ~p [f1] [f2] ~a {Array callback must have exactly two elements} 
s39: ~q ~r ~p [f1] [f2] ~a {Unsupported operand types: D + D} 
s40: ~q ~p ~t [f1] [f2] ~a {Object of class D could not be converted to string} 
s41: ~q ~p [f1] [f2] ~a {Only arrays and Traversables can be unpacked, D given} 
s42: ~q ~p [f1] [f2] ~a {Cannot use object of type D as array} 
s43: ~p [f1] [f2] ~a {q} 
s44: ~q ~p [f1] [f2] ~a {Object of class D could not be converted to string} 
s45: ~i ~q ~p [f1] [f2] ~a {Cannot access offset of type D on array} 
s46: ~p ~q [f1] [f2] ~a {Object of class D could not be converted to string} 
s47: ~q ~p [f1] [f2] ~a {Undefined constant D::NOPE} 
s48: ~q ~p [f1] [f2] ~a {strlen(): Argument #1 ($string) must be of type string, D given} 
bye
~q ~p ~a 