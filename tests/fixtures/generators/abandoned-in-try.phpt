--TEST--
An abandoned generator releases what a try block holds before its finally block
--FILE--
<?php
class D { function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; } function with(...$a) {} }
class T extends D { function __destruct() { echo '~', $this->n, '! '; throw new Exception("from $this->n"); } }
class It implements IteratorAggregate { function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; } function getIterator(): Iterator { yield 1; yield 2; } }
class P extends D {
    function f1($p) { $a = new D('a'); try { foreach ((function () { $i = new D('inner'); yield 1; yield 2; })() as $v) yield $v; } finally { echo '[f] '; } }
    function f2($p) { $a = new D('a'); foreach ([new D('out')] as $o) { unset($o); try { foreach (new It('it') as $v) yield $v; } finally { echo '[f] '; } } }
    function f3($p) { $a = new D('a'); try { try { foreach (new It('i1') as $v) (new D('r'))->with(new D('arg'), yield $v); } finally { echo '[f1] '; } } finally { echo '[f2] '; } }
    function f5($p) { $a = new D('a'); try { $x = [new D('t'), yield 1]; } finally { echo '[f ', isset($x) ? 'x' : '-', '] '; $z = new D('z'); } }
    function f6($p) { $a = new D('a'); try { yield 1; } finally { foreach (new It('fi') as $v) { echo "[$v] "; } } }
    function f7($p) { $a = new D('a'); $r = [1, 2, 3]; try { foreach ($r as &$x) { $x *= 2; yield $x; } } finally { unset($x); echo '[', implode(',', $r), '] '; $r[] = 4; $c = $r; $c[0] = 9; echo '[', implode(',', $r), '] '; } }
    function f8($p) { $a = new D('a'); try { new D(yield 1); } finally { echo '[f] '; } }
    function f9($p) { $a = new D('a'); foreach (new It('o1') as $q) { try { try { foreach (new It('i1') as $v) yield $v; } finally { echo '[f1] '; } foreach (new It('no') as $w); } finally { echo '[f2] '; } } }
    function f10($p) { $n = 'dyn'; $$n = new D('dyn'); try { foreach (new It('it') as $v) yield new D('k') => new D('v'); } finally { echo '[f] '; } }
    function f11($p) { $a = new D('a'); try { yield 1; } catch (Exception $e) { echo 'no '; } finally { echo '[f] '; } }
    function f13($p) { try { yield 1; } finally { echo '[f] '; yield from [1]; } }
    function f14($p) { $a = new D('a'); try { yield 1; } finally { echo '[t] '; try { try { throw new Exception('q'); } finally { echo '[in] '; } } catch (Exception $e) { echo 'caught '; $e = null; } } }
    function f15($p) { $a = new D('a'); try { yield from (function () { $i = new D('sub'); try { yield 1; } finally { echo '[sub] '; } })(); } finally { echo '[f] '; } }
    function f16($p) { $a = new D('a'); while (true) { try { foreach (new It('w') as $v) yield $v; } finally { echo '[f] '; } } }
}
function show($name, $make) { echo $name, ': '; try { $g = $make(); foreach ($g as $k => $_) { unset($k, $_); break; } unset($g); } catch (Throwable $e) { echo '{', get_class($e), ' ', $e->getMessage(), '} '; } unset($e); echo "\n"; }
foreach ([1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16] as $i) { show("f$i", fn() => (new P('this'))->{"f$i"}(new D('p'), new D('x1'), new D('x2'))); }
$u = function () { $u = new D('use'); return function () use ($u) { $a = new D('a'); try { foreach (new It('it') as $v) yield $v; } finally { echo '[f] '; } }; };
show('closure', fn() => $u()());
function t1() { $a = new D('a'); try { foreach ([new T('t')] as $v) { unset($v); (new D('r'))->with(new T('arg'), yield 1); } } finally { echo '[f] '; } }
function t2() { $a = new D('a'); try { try { (new D('r'))->with(new T('arg'), yield 1); } finally { echo '[f1] '; } } catch (Exception $e) { echo '[c ', $e->getMessage(), '] '; } finally { echo '[f2] '; } }
function t3() { $a = new T('a'); try { yield 1; } finally { echo '[f] '; } }
function t4() { $a = new D('a'); try { (new D('r'))->with(new T('arg'), yield 1); } finally { echo '[f] '; throw new LogicException('fin'); } }
foreach (['t1', 't2', 't3', 't4'] as $f) show($f, fn() => $f());
function g1() { try { foreach (new It('it') as $v) yield $v; } finally { echo '[f] '; } }
$g = g1(); $g->current(); echo "end: "; $h = [$g]; unset($g); $h = null; echo "\n";
$g = g1(); $g->current(); echo "shutdown: ";

unset($g);
function chain($e) { $o = []; for (; $e; $e = $e->getPrevious()) $o[] = $e->getMessage(); return implode(' < ', $o); }
function h1() { try { (new D('r'))->with(new T('p'), yield 1); } finally { throw new Exception('fin'); } }
function h2() { try { try { (new D('r'))->with(new T('p'), yield 1); } finally { throw new Exception('fin'); } } finally { echo '[o] '; } }
function h3() { $a = new T('a'); try { (new D('r'))->with(new T('p'), yield 1); } finally { echo '[f] '; } }
function h4() { try { (new D('r'))->with(new T('p'), yield 1); } finally { return 1; } }
function h5() { try { foreach ([new T('e')] as $v) { unset($v); try { (new D('r'))->with(new T('p'), yield 1); } finally { echo '[f1] '; } } } finally { echo '[f2] '; } }
foreach (['h1', 'h2', 'h3', 'h4', 'h5'] as $f) { echo $f, ': '; $g = $f(); $g->current(); try { unset($g); echo 'none'; } catch (Exception $e) { echo '{', chain($e), '}'; } unset($e); echo "\n"; }
--EXPECT--
f1: ~inner [f] ~p ~a ~this ~x1 ~x2 
f2: ~it [f] ~out ~p ~a ~this ~x1 ~x2 
f3: ~arg ~r ~i1 [f1] [f2] ~p ~a ~this ~x1 ~x2 
f5: ~t [f -] ~p ~a ~z ~this ~x1 ~x2 
f6: [1] [2] ~fi ~p ~a ~this ~x1 ~x2 
f7: [2,2,3] [2,2,3,4] ~p ~a ~this ~x1 ~x2 
f8: [f] ~p ~a ~this ~x1 ~x2 
f9: ~i1 [f1] [f2] ~o1 ~p ~a ~this ~x1 ~x2 
f10: ~it [f] ~dyn ~p ~this ~x1 ~x2 ~v ~k 
f11: [f] ~p ~a ~this ~x1 ~x2 
f13: [f] ~this {Error Cannot use "yield from" in a force-closed generator} ~p ~x1 ~x2 
f14: [t] [in] caught ~p ~a ~this ~x1 ~x2 
f15: [sub] ~sub [f] ~p ~a ~this ~x1 ~x2 
f16: ~w [f] ~p ~a ~this ~x1 ~x2 
closure: ~it [f] ~a ~use 
t1: ~arg! ~r ~t! [f] ~a {Exception from t} 
t2: ~arg! ~r [f1] [f2] ~a {Exception from arg} 
t3: [f] ~a! {Exception from a} 
t4: ~arg! ~r [f] ~a {LogicException fin} 
end: ~it [f] 
shutdown: ~it [f] h1: ~p! ~r {fin < from p}
h2: ~p! ~r [o] {fin < from p}
h3: ~p! ~r [f] ~a! {from a < from p}
h4: ~p! ~r {from p}
h5: ~p! ~r [f1] ~e! [f2] {from e < from p}
