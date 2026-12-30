--TEST--
Interrupted calls among branches, loops and instructions that fail
--FILE--
<?php
class D { public $o; public $t; function __construct(public $n, $t = false) { $this->t = $t; } function __destruct() { echo '~', $this->n, ' '; if ($this->t) throw new Exception($this->n); } function with(...$a) { return $this; } function two($a = 0, $b = 0, $c = 0) { return $this; } static function st($a = 0, $b = 0) {} }
function bad($x = 0) { throw new Exception('q'); } function f(...$a) {} function two($a = 0, $b = 0, $c = 0) {} function mk($n) { return new D($n); } function typed(int $x, $y = 0) {} function byref(&$x, $y) {}
function s1() { $a = new D('a'); $x = [new D('t'), new D('t2'), bad()]; two(new D('z'), new D('z2'), 3); }
function s2() { $a = new D('a'); foreach ([new D('e'), new D('e2')] as $v) { two(new D('p'), bad()); } two(new D('z'), new D('z2'), new D('z3')); }
function s3($c = true) { $a = new D('a'); two(new D('p'), $c ? f(new D('q'), bad()) : f(new D('r'), 1), two(new D('z'))); }
function s4($c = false) { $a = new D('a'); two(new D('p'), $c ? f(new D('q'), 1) : f(new D('r'), bad()), two(new D('z'))); }
function s5() { $a = new D('a'); f(new D('p'), two(new D('q'), f(new D('r'), two(new D('s'), bad())))); }
function s6() { $a = new D('a'); two(new D('p'), new Nope(new D('q'))); }
function s7() { $a = new D('a'); two(new D('p'), f(new D('q'), new Nope(1))); }
function s8() { $a = new D('a'); two(new D('p'), nope(new D('q'))); }
function s9() { $a = new D('a'); f(new D('p'), two(new D('q'), nope(1))); }
function s10() { $a = new D('a'); two(new D('p'), typed('x', new D('q'))); }
function s11() { $a = new D('a'); two(mk('p'), two(mk('q'), mk('r'), bad())); }
function s12() { $a = new D('a'); two(new D('p', true), two(new D('q', true), bad())); }
function s13() { $a = new D('a'); $s = 'x' . two(new D('p'), throw new Exception('q')); }
function s14() { $a = new D('a'); two(new D('p'), match (true) { default => two(new D('q'), bad()) }); }
function s15() { $a = new D('a'); two(new D('p'), $u ?? two(new D('q'), bad())); }
function s16() { $a = new D('a'); two([new D('p')], [[new D('q')], bad()]); }
function s17() { $a = new D('a'); for ($i = 0; $i < 3; $i++) two(new D("p$i"), $i == 1 ? bad() : 0); }
function s18() { $a = new D('a'); while (two(new D('p'), bad())) { two(new D('z')); } }
function s19() { $a = new D('a'); (new D('r'))->two(new D('p'), two(new D('q'), bad())); }
function s20() { $a = new D('a'); two(new D('p'), (new D('r'))->two(new D('q'), bad())); }
function s21() { $a = new D('a'); D::st(new D('p'), two(new D('q'), D::st(new D('r'), bad()))); }
function s22() { $a = new D('a'); $o = new D('o'); two($o, $o = null, bad()); }
function s23() { $a = new D('a'); $o = new D('o'); $o->two($o, two($o, $o = null, bad())); }
function s24() { $a = new D('a'); return two(new D('p'), bad()); }
function s25() { $a = new D('a'); echo two(new D('p'), bad()), 'x'; }
function s26() { $a = new D('a'); foreach (two(new D('p'), bad()) as $x) {} }
function s27() { $a = new D('a'); foreach ([new D('e')] as $k => $v) foreach ([new D('i')] as $w) { $v = $w = 0; two(new D('p'), bad()); } }
function s28() { $a = new D('a'); two(new D('p'), array_map(fn($x) => two(new D("q$x"), bad()), [1])); }
function s29() { $a = new D('a'); two(new D('p'), strlen(two(new D('q'), bad()))); }
function s30() { $a = new D('a'); two(new D('p'), "s" . new D('q')); }
function s31() { $a = new D('a'); two(new D('p'), clone new D('q'), bad()); }
function s32() { $a = new D('a'); two(new D('p'), b: two(new D('q'), c: new D('r'), b: bad())); }
function s33() { $a = new D('a'); $l = [new D('t'), two(new D('p'), [new D('t2'), two(new D('q'), [new D('t3'), bad()])])]; }
function s34() { $a = new D('a'); two(new D('p'), new D('q') + 1); }
function s35() { $a = new D('a'); two(new D('p'), [new D('t'), (new D('q'))->nope()]); }
function s36() { $a = new D('a'); two(new D('p'), [1, new D('k') => new D('v')]); }
function s37() { $a = new D('a'); two(new D('p'), -(new D('q'))); }
function s38() { $a = new D('a'); two(new D('p'), [new D('z')]()); }
function s39() { $a = new D('a'); f(new D('p'), new D('q') + new D('r')); }
function s40() { $a = new D('a'); $x = [new D('t'), two(new D('p'), new D('q') . 'x')]; }
function s41() { $a = new D('a'); two(new D('p'), [...new D('q')]); }
function s42() { $a = new D('a'); two(new D('p'), (new D('q'))[1]); }
function s43() { $a = new D('a'); two(new D('p'), throw new Exception('q')); }
function s44() { $a = new D('a'); two(new D('p'), (string) new D('q')); }
function s45() { $a = new D('a'); two(new D('p'), [new D('q')][new D('i')]); }
function s46() { $a = new D('a'); f(new D('p'), new D('q'), "$a" . 1); }
function s47() { $a = new D('a'); two(new D('p'), (new D('q'))::NOPE); }
function s48() { $a = new D('a'); two(new D('p'), strlen(new D('q'))); }
function show($n, $f) { echo $n, ': '; try { $f(); echo 'none'; } catch (Throwable $e) { for (; $e; $e = $e->getPrevious()) echo '{', explode(', called in', $e->getMessage())[0], '} '; unset($e); } echo "\n"; }
for ($i = 1; $i <= 48; $i++) show("s$i", "s$i");
function x1() { $a = new D('a'); two(new D('p'), f(new D('q'), exit("bye\n"))); }
x1();
--EXPECT--
s1: ~t ~t2 ~a {q} 
s2: ~p ~e2 ~a ~e {q} 
s3: ~q ~p ~a {q} 
s4: ~r ~p ~a {q} 
s5: ~s ~r ~q ~p ~a {q} 
s6: ~p ~a {Class "Nope" not found} 
s7: ~q ~p ~a {Class "Nope" not found} 
s8: ~p ~a {Call to undefined function nope()} 
s9: ~q ~p ~a {Call to undefined function nope()} 
s10: ~p ~a {typed(): Argument #1 ($x) must be of type int, string given} ~q 
s11: ~q ~r ~p ~a {q} 
s12: ~q ~p ~a {p} {q} {q} 
s13: ~p ~a {q} 
s14: ~q ~p ~a {q} 
s15: ~q ~p ~a {q} 
s16: ~p ~q ~a {q} 
s17: ~p0 ~p1 ~a {q} 
s18: ~p ~a {q} 
s19: ~q ~p ~r ~a {q} 
s20: ~q ~r ~p ~a {q} 
s21: ~r ~q ~p ~a {q} 
s22: ~o ~a {q} 
s23: ~o ~a {q} 
s24: ~p ~a {q} 
s25: ~p ~a {q} 
s26: ~p ~a {q} 
s27: ~p ~e ~i ~a {q} 
s28: ~q1 ~p ~a {q} 
s29: ~q ~p ~a {q} 
s30: ~q ~p ~a {Object of class D could not be converted to string} 
s31: ~q ~p ~q ~a {q} 
s32: ~q ~r ~p ~a {q} 
s33: ~q ~p ~t ~t2 ~t3 ~a {q} 
s34: ~q ~p ~a {Unsupported operand types: D + int} 
s35: ~q ~p ~t ~a {Call to undefined method D::nope()} 
s36: ~v ~k ~p ~a {Cannot access offset of type D on array} 
s37: ~q ~p ~a {Unsupported operand types: D * int} 
s38: ~z ~p ~a {Array callback must have exactly two elements} 
s39: ~q ~r ~p ~a {Unsupported operand types: D + D} 
s40: ~q ~p ~t ~a {Object of class D could not be converted to string} 
s41: ~q ~p ~a {Only arrays and Traversables can be unpacked, D given} 
s42: ~q ~p ~a {Cannot use object of type D as array} 
s43: ~p ~a {q} 
s44: ~q ~p ~a {Object of class D could not be converted to string} 
s45: ~i ~q ~p ~a {Cannot access offset of type D on array} 
s46: ~p ~q ~a {Object of class D could not be converted to string} 
s47: ~q ~p ~a {Undefined constant D::NOPE} 
s48: ~q ~p ~a {strlen(): Argument #1 ($string) must be of type string, D given} 
bye
~q ~p ~a 