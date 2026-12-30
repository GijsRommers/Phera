--TEST--
Values of interrupted calls that own an object together, with quiet and throwing destructors
--FILE--
<?php
class D { static $throw = false; public $o; function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; if (self::$throw) throw new Exception($this->n); } function with(...$a) {} static function st($a = 0, $b = 0, $c = 0, $d = 0) {} }
function four($a = 0, $b = 0, $c = 0, $d = 0) {} function bad() { throw new Exception('bad'); } function f(...$a) {}
function c1() { $x = new D('x'); four($x, $x, new D('p'), [$x = null, bad()]); }
function c2() { $x = new D('x'); four(new D('p'), $x, $x, [$x = null, bad()]); }
function c3() { $x = new D('x'); four($x, new D('p'), $x, [$x = null, bad()]); }
function c4() { $x = new D('x'); D::st($x, $x, new D('p'), [$x = null, bad()]); }
function c5() { $x = new D('x'); $y = [$x, $x]; four($y, $x, new D('p'), [$x = $y = null, bad()]); }
function c6() { $x = new D('x'); four([$x], [$x], new D('p'), [$x = null, bad()]); }
function c7() { $x = new D('x'); four($x, four($x, new D('q'), [$x = null, bad()])); }
function c8() { $x = new D('x'); four($x, f($x, new D('q'), [$x = null, bad()])); }
function c9() { $x = new D('x'); f($x, four($x, new D('q'), [$x = null, bad()])); }
function c10() { $x = new D('x'); $l = [$x, four($x, new D('q'), [$x = null, bad()])]; }
function c11() { $x = new D('x'); $l = [$x, $x, new D('t'), four(new D('q'), [$x = null, bad()])]; }
function c12() { $x = new D('x'); foreach ([$x] as $v) { $v = null; four($x, new D('q'), [$x = null, bad()]); } }
function c13() { $x = new D('x'); $g = function () use ($x) {}; four($g, $x, new D('p'), [$x = $g = null, bad()]); }
function c14() { $x = new D('x'); $x->o = new D('in'); four($x, $x->o, new D('p'), [$x = null, bad()]); }
function c15() { $x = new D('x'); $r = &$x; four([&$r], $x, new D('p'), [$x = null, bad()]); }
function c16() { $x = new D('x'); $x->with($x, four($x, new D('p'), [$x = null, bad()])); }
function c17() { $x = new D('x'); four($x, $x, new D('p'), max($x = null, bad())); }
function c18() { $x = new D('x'); $y = new D('y'); four($x, $y, $x, [$x = null, four($y, new D('p'), [$y = null, bad()])]); }
function t1() { $x = new D('x'); try { four($x, $x, new D('p'), [$x = null, bad()]); } catch (Exception) { echo 'c '; } echo 'e '; }
function t2() { $x = new D('x'); try { four($x, $x, new D('p'), [$x = null, bad()]); } finally { echo 'f '; } }
function t3() { $x = new D('x'); foreach ([1] as $v) try { four($x, four($x, new D('p'), [$x = null, bad()])); } finally { echo 'f '; } }
function r1() { four(new D('p'), (new D('recv'))->with(bad())); }
function r2() { $x = new D('x'); four(new D('p'), $x, $x->with(new D('arg'), $x = null, bad())); }
function r3() { $x = new D('x'); $l = [new D('p'), $x, $x->with(new D('arg'), $x = null, bad())]; }
function r4() { four(new D('p'), (new D('recv'))->with(new D('q'), (new D('r2'))->with(bad()))); }
function r5() { $x = new D('x'); f(new D('p'), $x, $x->with(new D('arg'), $x = null, bad())); }
function r6() { $x = new D('x'); four(new D('p'), $x, $x->nope(new D('arg'), $x = null, bad())); }
function r7() { $x = new D('x'); $x->with(new D('p'), $x, $x->with(new D('arg'), $x = null, bad())); }
function r8() { try { four(new D('p'), (new D('recv'))->with(bad())); } finally { echo 'f '; } }
function r9() { $x = new D('x'); try { four(new D('p'), $x, $x->with(new D('arg'), $x = null, bad())); } catch (Exception) { echo 'c '; } }
function n1() { $x = new D('x'); $y = new D('y'); four($y, array_merge([[$y, $x]], $y, [$y = $x = null, bad()])); }
function n2() { $x = new D('x'); $y = new D('y'); four($y, four([[$y, $x]], $y, [$y = $x = null, bad()])); }
function n3() { $x = new D('x'); $y = new D('y'); four($y, 7, four([[$y, $x]], 7, $y, D::st([$y = $x = null, bad()]))); }
function n4() { $x = new D('x'); $y = new D('y'); f($y, f([[$y, $x]], $y, [$y = $x = null, bad()])); }
function show($n) {
    foreach ([false, true] as D::$throw) {
        echo $n, ': ';
        try { $n(); } catch (Throwable $e) { for ($p = $e; $p; $p = $p->getPrevious()) echo '[', $p->getMessage(), ']'; unset($p); D::$throw = false; unset($e); }
        echo "\n";
    }
}
foreach (['c' => 18, 't' => 3, 'r' => 9, 'n' => 4] as $kind => $count) for ($i = 1; $i <= $count; $i++) show($kind . $i);
--EXPECT--
c1: ~x ~p [bad]
c1: ~x ~p [p][x][bad]
c2: ~p ~x [bad]
c2: ~p ~x [x][p][bad]
c3: ~p ~x [bad]
c3: ~p ~x [x][p][bad]
c4: ~x ~p [bad]
c4: ~x ~p [p][x][bad]
c5: ~x ~p [bad]
c5: ~x ~p [p][x][bad]
c6: ~x ~p [bad]
c6: ~x ~p [p][x][bad]
c7: ~q ~x [bad]
c7: ~q ~x [x][q][bad]
c8: ~q ~x [bad]
c8: ~q ~x [x][q][bad]
c9: ~q ~x [bad]
c9: ~q ~x [x][q][bad]
c10: ~q ~x [bad]
c10: ~q ~x [x][q][bad]
c11: ~q ~x ~t [bad]
c11: ~q ~x ~t [t][x][q][bad]
c12: ~q ~x [bad]
c12: ~q ~x [x][q][bad]
c13: ~x ~p [bad]
c13: ~x ~p [p][x][bad]
c14: ~x ~in ~p [bad]
c14: ~x ~in ~p [p][in][x][bad]
c15: ~x ~p [bad]
c15: ~x ~p [p][x][bad]
c16: ~p ~x [bad]
c16: ~p ~x [x][p][bad]
c17: ~x ~p [bad]
c17: ~x ~p [p][x][bad]
c18: ~p ~y ~x [bad]
c18: ~p ~y ~x [x][y][p][bad]
t1: ~x ~p c e 
t1: ~x ~p c e 
t2: ~x ~p f [bad]
t2: ~x ~p f [p][x][bad]
t3: ~p ~x f [bad]
t3: ~p ~x f [x][p][bad]
r1: ~recv ~p [bad]
r1: ~recv ~p [p][recv][bad]
r2: ~arg ~p ~x [bad]
r2: ~arg ~p ~x [x][p][arg][bad]
r3: ~arg ~p ~x [bad]
r3: ~arg ~p ~x [x][p][arg][bad]
r4: ~r2 ~q ~recv ~p [bad]
r4: ~r2 ~q ~recv ~p [p][recv][q][r2][bad]
r5: ~arg ~p ~x [bad]
r5: ~arg ~p ~x [x][p][arg][bad]
r6: ~p ~x [Call to undefined method D::nope()]
r6: ~p ~x [x][p][Call to undefined method D::nope()]
r7: ~arg ~p ~x [bad]
r7: ~arg ~p ~x [x][p][arg][bad]
r8: ~recv ~p f [bad]
r8: ~recv ~p f [p][recv][bad]
r9: ~arg ~p ~x c 
r9: ~arg ~p ~x c 
n1: ~x ~y [bad]
n1: ~x ~y [y][x][bad]
n2: ~x ~y [bad]
n2: ~x ~y [y][x][bad]
n3: ~x ~y [bad]
n3: ~x ~y [y][x][bad]
n4: ~x ~y [bad]
n4: ~x ~y [y][x][bad]
