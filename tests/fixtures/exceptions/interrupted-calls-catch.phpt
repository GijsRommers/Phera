--TEST--
An exception releases the calls it interrupts before the catch block
--FILE--
<?php
class D { public $o; public $t; function __construct(public $n, $t = false) { $this->t = $t; } function __destruct() { echo '~', $this->n, ' '; if ($this->t) throw new Exception($this->n); }
 function with(...$a) { return $this; } function two($a = 0, $b = 0, $c = 0) { return $this; } static function st(...$a) {} function __call($n, $a) {} static function __callStatic($n, $a) {} function __invoke(...$a) {}
 function m1() { $a = new D('a'); $this->with(new D('p'), bad()); }
 function m2() { $a = new D('a'); $this->with(new D('p'), (new D('r'))->with(new D('q'), bad())); }
 function m3() { $a = new D('a'); $this->magic(new D('p'), bad()); } }
class E extends D { function __construct($n, $x = 0) { parent::__construct($n, false); } function k() { parent::with(new D('p'), bad()); } }
class C2 extends D { function __construct($n, ...$x) { $this->n = $n; $l = new D('l'); $this->with(new D('p'), bad()); } }
class C3 extends D { function __construct($n, ...$x) { $l = new D('l'); parent::__construct($n, bad()); } }
class It extends D implements Iterator { function rewind(): void {} function valid(): bool { return true; } function current(): mixed { return 1; } function key(): mixed { return 0; } function next(): void {} }
class G extends D implements IteratorAggregate { function getIterator(): Iterator { yield 1; yield 2; } }
class W extends ArrayObject { function __destruct() { echo '~w '; } }
function bad($m = 'q') { throw new Exception($m); }
function f(...$a) {} function two($a = 0, $b = 0, $c = 0) {}
function a1() { $a = new D('a'); try { f(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a2() { $a = new D('a'); try { f(new D('p'), two(new D('q'), new D('q2'), bad())); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a3() { $a = new D('a'); try { (new D('r'))->with(new D('p'), (new D('s'))->two(new D('q'), bad())); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a4() { $a = new D('a'); try { f(new D('p'), k: new D('k'), z: bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a5() { $a = new D('a'); try { two(new D('p'), c: new D('c'), b: bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a6() { $a = new D('a'); try { (new D('r'))->magic(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a7() { $a = new D('a'); try { D::magic(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a8() { $a = new D('a'); try { D::st(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a9() { $a = new D('a'); try { $u = new D('u'); (function (...$a) use ($u) {})(new D('p'), $u = bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a10() { $u = new D('u'); $f = function (...$a) use ($u) {}; unset($u); $f(new D('p'), $f = null, bad()); }
function a11() { $a = new D('a'); try { (new D('inv'))(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a12() { $a = new D('a'); try { $o = new D('o'); $o->with(new D('p'), $o = null, bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a13() { $a = new D('a'); try { new D(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a14() { $a = new D('a'); try { new W(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a15() { $a = new D('a'); try { new C2('c2'); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a16() { $a = new D('a'); try { new C3('c3'); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a17() { $a = new D('a'); try { max(new D('p'), new D('p2'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a18() { $a = new D('a'); try { [new D('r'), 'with'](new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a19() { $a = new D('a'); try { $x = [new D('t1'), (new D('r'))->with(new D('p'), bad())]; } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a20() { $a = new D('a'); try { foreach (new It('it') as $v) (new D('r'))->with(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a21() { $a = new D('a'); try { foreach (new G('g') as $v) f(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a22() { $a = new D('a'); try { foreach ([new D('e'), new D('e2')] as $v) f(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a23() { $a = new D('a'); try { foreach (new It('it') as $v) foreach (new It('in') as $w) f(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a24() { $a = new D('a'); try { f(...[new D('p'), new D('p2')], k: bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a25() { $a = new D('a'); try { f(new D('p', true), new D('p2'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a26() { $a = new D('a'); try { f([new D('p'), new D('p2')], [[new D('p3')]], bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a27() { $a = new D('a'); try { $x = 'x' . (new D('r'))->with(new D('p'), 'y' . bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a28() { $a = new D('a'); try { (new E('e'))->k(); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a29() { $a = new D('a'); try { (new D('r'))->with(new D('p'))->with(new D('p2'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a30() { $a = new D('a'); try { $p = new D('s'); f($p, $p, $p = null, bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a31() { $a = new D('a'); try { $x = new D('par'); $x->o = new D('child'); two($x, $x->o, $x = bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a32() { $a = new D('a'); try { array_map(function ($v) { $l = new D('l'); f(new D('p'), bad()); }, [new D('m')]); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a33() { $a = new D('a'); try { f(new D('p'), exit(bad())); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a34() { static $n = 0; $a = new D('a' . ++$n); if ($n < 3) f(new D("p$n"), a34()); else f(new D('p3'), bad()); }
function a35() { $a = new D('a'); try { $g = (function () { $l = new D('l'); (new D('r'))->with(new D('p'), yield 1); })(); $g->current(); $g->throw(new Exception('q')); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a36() { $a = new D('a'); try { $g = (function () { $l = new D('l'); (new D('r'))->with(new D('p'), bad(yield 1)); })(); $g->current(); $g->send('q'); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a37() { $a = new D('a'); try { call_user_func([new D('r'), 'with'], new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a38() { $a = new D('a'); try { $s = 'f'; $s(new D('p'), new D('p2'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a39() { $a = new D('a'); try { $x = new D('r'); $x?->with(new D('p'), $x = null, bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a40() { $a = new D('a'); try { (clone new D('r'))->with(new D('p'), bad()); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a41() { $a = new D('a'); try { $x = [new D('t'), 'k' => [new D('t2'), bad()]]; } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a42() { $a = new D('a'); try { f(new D('p'), new class(new D('q'), bad()) { function __construct(...$a) {} }); } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; unset($e); } echo 'after '; }
function a43() { return (new D('this'))->m1(); } function a44() { return (new D('this'))->m2(); } function a45() { return (new D('this'))->m3(); }
function show($n, $f, $x) { echo $n, ': '; try { $f($x, new D('x1')); echo 'none'; } catch (Exception $e) { unset($x); for (; $e; $e = $e->getPrevious()) echo '{', $e->getMessage(), '} '; unset($e); } echo "\n"; }
$fs = array_filter(get_defined_functions()['user'], fn($f) => preg_match('/^a\d+$/', $f));
foreach ($fs as $f) show($f, $f, 0);
--EXPECT--
a1: ~p [c q] after ~a ~x1 none
a2: ~q ~q2 ~p [c q] after ~a ~x1 none
a3: ~q ~s ~p ~r [c q] after ~a ~x1 none
a4: ~p ~k [c q] after ~a ~x1 none
a5: ~p ~c [c q] after ~a ~x1 none
a6: ~p ~r [c q] after ~a ~x1 none
a7: ~p [c q] after ~a ~x1 none
a8: ~p [c q] after ~a ~x1 none
a9: ~p [c q] after ~a ~u ~x1 none
a10: ~p ~u {q} ~x1 
a11: ~p ~inv [c q] after ~a ~x1 none
a12: ~p ~o [c q] after ~a ~x1 none
a13: ~p [c q] after ~a ~x1 none
a14: ~p [c q] after ~a ~x1 none
a15: ~p ~l [c q] after ~a ~x1 none
a16: ~l [c q] after ~a ~x1 none
a17: ~p ~p2 [c q] after ~a ~x1 none
a18: ~p ~r [c q] after ~a ~x1 none
a19: ~p ~r ~t1 [c q] after ~a ~x1 none
a20: ~p ~r ~it [c q] after ~a ~x1 none
a21: ~p ~g [c q] after ~a ~x1 none
a22: ~p ~e2 [c q] after ~a ~e ~x1 none
a23: ~p ~it ~in [c q] after ~a ~x1 none
a24: ~p ~p2 [c q] after ~a ~x1 none
a25: ~p ~p2 [c p] after ~a ~x1 none
a26: ~p ~p2 ~p3 [c q] after ~a ~x1 none
a27: ~p ~r [c q] after ~a ~x1 none
a28: ~p ~e [c q] after ~a ~x1 none
a29: ~p ~p2 ~r [c q] after ~a ~x1 none
a30: ~s [c q] after ~a ~x1 none
a31: [c q] after ~a ~par ~child ~x1 none
a32: ~p ~l [c q] ~m after ~a ~x1 none
a33: ~p [c q] after ~a ~x1 none
a34: ~p3 ~a3 ~p2 ~a2 ~p1 ~a1 {q} ~x1 
a35: ~p ~r ~l [c q] after ~a ~x1 none
a36: ~p ~r ~l [c q] after ~a ~x1 none
a37: ~p ~r [c q] after ~a ~x1 none
a38: ~p ~p2 [c q] after ~a ~x1 none
a39: ~p ~r [c q] after ~a ~x1 none
a40: ~r ~p ~r [c q] after ~a ~x1 none
a41: ~t ~t2 [c q] after ~a ~x1 none
a42: ~q ~p [c q] after ~a ~x1 none
a43: ~p ~a ~this {q} ~x1 
a44: ~q ~r ~p ~a ~this {q} ~x1 
a45: ~p ~a ~this {q} ~x1 
