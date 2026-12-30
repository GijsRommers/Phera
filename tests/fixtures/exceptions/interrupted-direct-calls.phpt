--TEST--
The arguments of an interrupted call to a known function go before the temporaries around it
--FILE--
<?php
class D { public $o; function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; } function with(...$a) {} function two($a = 0, $b = 0, $c = 0) {} static function st($a = 0, $b = 0) {} }
function bad() { throw new Exception('q'); } function f(...$a) {} function two($a = 0, $b = 0, $c = 0) {}
function b1() { $a = new D('a'); two(new D('p'), two(new D('q'), bad())); }
function b2() { $a = new D('a'); $x = [new D('t'), two(new D('p'), new D('p2'), bad())]; }
function b3() { $a = new D('a'); two(new D('p'), [new D('t'), bad()]); }
function b4() { $a = new D('a'); two(new D('p'), [new D('t'), two(new D('q'), bad())]); }
function b5() { $a = new D('a'); two(new D('p'), f(new D('q'), bad())); }
function b6() { $a = new D('a'); two(new D('p'), f(new D('q'), two(new D('r'), bad()))); }
function b7() { $a = new D('a'); foreach ([new D('e')] as $v) { $v = 0; two(new D('p'), bad()); } }
function b8() { $a = new D('a'); D::st(new D('p'), D::st(new D('q'), bad())); }
function b9() { $a = new D('a'); two(new D('p'), max(new D('m'), min(new D('n'), bad()))); }
function b10() { $a = new D('a'); $r = new D('o'); $r->two(new D('p'), $r->two(new D('q'), bad())); }
function b11() { $a = new D('a'); $x = [new D('t'), 'a' => [new D('t2'), two(new D('p'), bad())]]; }
function b12() { $a = new D('a'); two(new D('p'), two(new D('q')), bad()); }
function b13() { $a = new D('a'); two(new D('p'), 1 ? bad() : 2, two(new D('z'))); }
function b14() { $a = new D('a'); foreach (new ArrayIterator([new D('e')]) as $v) { $v = 0; f(new D('p'), bad()); } }
function show($n, $f) { echo $n, ': '; try { $f(); } catch (Exception $e) { unset($e); } echo "\n"; }
for ($i = 1; $i <= 14; $i++) show("b$i", "b$i");
--EXPECT--
b1: ~q ~p ~a 
b2: ~p ~p2 ~t ~a 
b3: ~p ~t ~a 
b4: ~q ~p ~t ~a 
b5: ~q ~p ~a 
b6: ~r ~q ~p ~a 
b7: ~p ~e ~a 
b8: ~q ~p ~a 
b9: ~p ~m ~n ~a 
b10: ~q ~p ~a ~o 
b11: ~p ~t ~t2 ~a 
b12: ~q ~p ~a 
b13: ~p ~a 
b14: ~p ~e ~a 
