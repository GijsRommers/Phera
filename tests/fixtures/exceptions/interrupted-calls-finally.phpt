--TEST--
An exception releases the calls it interrupts before the finally block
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
function a1() { $a = new D('a'); try { f(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a2() { $a = new D('a'); try { f(new D('p'), two(new D('q'), new D('q2'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a3() { $a = new D('a'); try { (new D('r'))->with(new D('p'), (new D('s'))->two(new D('q'), bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a4() { $a = new D('a'); try { f(new D('p'), k: new D('k'), z: bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a5() { $a = new D('a'); try { two(new D('p'), c: new D('c'), b: bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a6() { $a = new D('a'); try { (new D('r'))->magic(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a7() { $a = new D('a'); try { D::magic(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a8() { $a = new D('a'); try { D::st(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a9() { $a = new D('a'); try { $u = new D('u'); (function (...$a) use ($u) {})(new D('p'), $u = bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a10() { $u = new D('u'); $f = function (...$a) use ($u) {}; unset($u); $f(new D('p'), $f = null, bad()); }
function a11() { $a = new D('a'); try { (new D('inv'))(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a12() { $a = new D('a'); try { $o = new D('o'); $o->with(new D('p'), $o = null, bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a13() { $a = new D('a'); try { new D(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a14() { $a = new D('a'); try { new W(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a15() { $a = new D('a'); try { new C2('c2'); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a16() { $a = new D('a'); try { new C3('c3'); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a17() { $a = new D('a'); try { max(new D('p'), new D('p2'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a18() { $a = new D('a'); try { [new D('r'), 'with'](new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a19() { $a = new D('a'); try { $x = [new D('t1'), (new D('r'))->with(new D('p'), bad())]; } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a20() { $a = new D('a'); try { foreach (new It('it') as $v) (new D('r'))->with(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a21() { $a = new D('a'); try { foreach (new G('g') as $v) f(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a22() { $a = new D('a'); try { foreach ([new D('e'), new D('e2')] as $v) f(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a23() { $a = new D('a'); try { foreach (new It('it') as $v) foreach (new It('in') as $w) f(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a24() { $a = new D('a'); try { f(...[new D('p'), new D('p2')], k: bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a25() { $a = new D('a'); try { f(new D('p', true), new D('p2'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a26() { $a = new D('a'); try { f([new D('p'), new D('p2')], [[new D('p3')]], bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a27() { $a = new D('a'); try { $x = 'x' . (new D('r'))->with(new D('p'), 'y' . bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a28() { $a = new D('a'); try { (new E('e'))->k(); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a29() { $a = new D('a'); try { (new D('r'))->with(new D('p'))->with(new D('p2'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a30() { $a = new D('a'); try { $p = new D('s'); f($p, $p, $p = null, bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a31() { $a = new D('a'); try { $x = new D('par'); $x->o = new D('child'); two($x, $x->o, $x = bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a32() { $a = new D('a'); try { array_map(function ($v) { $l = new D('l'); f(new D('p'), bad()); }, [new D('m')]); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a33() { $a = new D('a'); try { f(new D('p'), exit(bad())); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a34() { static $n = 0; $a = new D('a' . ++$n); if ($n < 3) f(new D("p$n"), a34()); else f(new D('p3'), bad()); }
function a35() { $a = new D('a'); try { $g = (function () { $l = new D('l'); (new D('r'))->with(new D('p'), yield 1); })(); $g->current(); $g->throw(new Exception('q')); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a36() { $a = new D('a'); try { $g = (function () { $l = new D('l'); (new D('r'))->with(new D('p'), bad(yield 1)); })(); $g->current(); $g->send('q'); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a37() { $a = new D('a'); try { call_user_func([new D('r'), 'with'], new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a38() { $a = new D('a'); try { $s = 'f'; $s(new D('p'), new D('p2'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a39() { $a = new D('a'); try { $x = new D('r'); $x?->with(new D('p'), $x = null, bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a40() { $a = new D('a'); try { (clone new D('r'))->with(new D('p'), bad()); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a41() { $a = new D('a'); try { $x = [new D('t'), 'k' => [new D('t2'), bad()]]; } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a42() { $a = new D('a'); try { f(new D('p'), new class(new D('q'), bad()) { function __construct(...$a) {} }); } finally { echo '[f1] '; echo '[f2] '; } echo 'after '; }
function a43() { return (new D('this'))->m1(); } function a44() { return (new D('this'))->m2(); } function a45() { return (new D('this'))->m3(); }
function show($n, $f, $x) { echo $n, ': '; try { $f($x, new D('x1')); echo 'none'; } catch (Exception $e) { unset($x); for (; $e; $e = $e->getPrevious()) echo '{', $e->getMessage(), '} '; unset($e); } echo "\n"; }
$fs = array_filter(get_defined_functions()['user'], fn($f) => preg_match('/^a\d+$/', $f));
foreach ($fs as $f) show($f, $f, 0);
--EXPECT--
a1: ~p [f1] [f2] ~a {q} ~x1 
a2: ~q ~q2 ~p [f1] [f2] ~a {q} ~x1 
a3: ~q ~s ~p ~r [f1] [f2] ~a {q} ~x1 
a4: ~p ~k [f1] [f2] ~a {q} ~x1 
a5: ~p ~c [f1] [f2] ~a {q} ~x1 
a6: ~p ~r [f1] [f2] ~a {q} ~x1 
a7: ~p [f1] [f2] ~a {q} ~x1 
a8: ~p [f1] [f2] ~a {q} ~x1 
a9: ~p [f1] [f2] ~a ~u {q} ~x1 
a10: ~p ~u {q} ~x1 
a11: ~p ~inv [f1] [f2] ~a {q} ~x1 
a12: ~p ~o [f1] [f2] ~a {q} ~x1 
a13: ~p [f1] [f2] ~a {q} ~x1 
a14: ~p [f1] [f2] ~a {q} ~x1 
a15: ~p ~l [f1] [f2] ~a {q} ~x1 
a16: ~l [f1] [f2] ~a {q} ~x1 
a17: ~p ~p2 [f1] [f2] ~a {q} ~x1 
a18: ~p ~r [f1] [f2] ~a {q} ~x1 
a19: ~p ~r ~t1 [f1] [f2] ~a {q} ~x1 
a20: ~p ~r ~it [f1] [f2] ~a {q} ~x1 
a21: ~p ~g [f1] [f2] ~a {q} ~x1 
a22: ~p ~e2 [f1] [f2] ~a ~e {q} ~x1 
a23: ~p ~it ~in [f1] [f2] ~a {q} ~x1 
a24: ~p ~p2 [f1] [f2] ~a {q} ~x1 
a25: ~p ~p2 [f1] [f2] ~a {p} {q} ~x1 
a26: ~p ~p2 ~p3 [f1] [f2] ~a {q} ~x1 
a27: ~p ~r [f1] [f2] ~a {q} ~x1 
a28: ~p ~e [f1] [f2] ~a {q} ~x1 
a29: ~p ~p2 ~r [f1] [f2] ~a {q} ~x1 
a30: ~s [f1] [f2] ~a {q} ~x1 
a31: [f1] [f2] ~a ~par ~child {q} ~x1 
a32: ~p ~l [f1] [f2] ~a {q} ~m ~x1 
a33: ~p [f1] [f2] ~a {q} ~x1 
a34: ~p3 ~a3 ~p2 ~a2 ~p1 ~a1 {q} ~x1 
a35: ~p ~r ~l [f1] [f2] ~a {q} ~x1 
a36: ~p ~r ~l [f1] [f2] ~a {q} ~x1 
a37: ~p ~r [f1] [f2] ~a {q} ~x1 
a38: ~p ~p2 [f1] [f2] ~a {q} ~x1 
a39: ~p ~r [f1] [f2] ~a {q} ~x1 
a40: ~r ~p ~r [f1] [f2] ~a {q} ~x1 
a41: ~t ~t2 [f1] [f2] ~a {q} ~x1 
a42: ~q ~p [f1] [f2] ~a {q} ~x1 
a43: ~p ~a ~this {q} ~x1 
a44: ~q ~r ~p ~a ~this {q} ~x1 
a45: ~p ~a ~this {q} ~x1 
