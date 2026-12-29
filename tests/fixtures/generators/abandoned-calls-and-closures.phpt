--TEST--
An abandoned generator releases its unfinished calls and its closure in order
--FILE--
<?php
class D { function __construct(public $n) {} function __destruct() { echo '~', $this->n, ' '; }
    function with(...$a) {}
    static function stat(...$a) {}
    function __call($m, $a) {}
    function mk() { $u = new D('use'); return function ($p) use ($u) { $a = new D('local'); if (!$p) { try {} finally {} } yield 1; }; }
    function mk2() { $u = new D('use'); return function () use ($u) { $a = new D('a'); try { echo ''; } finally {} foreach ([new D('row')] as $v) { unset($v); yield 1; } }; }
    function mk3() { $u = new D('use'); return function () use ($u) { $a = new D('a'); try { echo ''; } finally {} yield new D('key') => new D('value'); }; }
    function mk4() { $u = new D('use'); return function () use ($u) { $a = new D('a'); try { yield 1; } finally { echo '[f] '; } }; }
    function mk5() { $u = new D('use'); return function () use ($u) { $a = new D('a'); try { echo ''; } finally {} yield from [new D('e1'), new D('e2')]; }; }
    function mk6($g) { $u = new D('use'); return function () use ($u, $g) { $a = new D('a'); try { echo ''; } finally {} yield from $g; }; }
}
class Wrap extends ArrayObject { function __destruct() { echo '~wrap '; } }
class Ex extends Exception { function __destruct() { echo '~ex '; } }
function fn1(...$a) {}
function n1() { (new D('recv'))->with(key: new D('named'), last: yield 1); }
function n2() { (new D('recv'))->with(new D('arg'), key: new D('named'), last: yield 1); }
function n3() { fn1(new D('arg'), key: new D('named'), two: new D('named2'), last: yield 1); }
function n4() { D::stat(new D('arg'), key: new D('named'), last: yield 1); }
function n5() { (new D('recv'))->undefined(new D('arg'), key: new D('named'), last: yield 1); }
function n6() { $f = function (...$a) {}; $f(new D('arg'), key: new D('named'), last: yield 1); }
function n7() { (new D('o'))->with(new D('p'), k: (new D('i'))->with(new D('q'), z: new D('r'), y: yield 1)); }
function n8() { $x = new D('x'); $x->with(new D('arg'), key: new D('named'), last: yield 1); }
function n9() { fn1(...[new D('s1'), new D('s2')], ...['k' => new D('s3')], z: yield 1); }
function c1() { new Wrap(yield 1); }
function c2() { new Ex(new D('msg'), yield 1); }
function c3() { new D(yield 1); }
function c4() { new Wrap([new D('in')], yield 1); }
function show($name, $g) { echo $name, ': '; foreach ($g as $_) { unset($_); break; } unset($g); echo "\n"; }
foreach (['mk', 'mk2', 'mk3', 'mk4', 'mk5'] as $m) { echo $m, ': '; foreach ((new D('this'))->$m()(1, new D('x1'), new D('x2')) as $_) { unset($_); break; } echo "| "; foreach ((new D('this'))->$m()(1) as $_) { unset($_); break; } echo "\n"; }
echo 'mk6: '; foreach ((new D('this'))->mk6((new D('that'))->mk2()())() as $_) { break; } echo "\n";
foreach (['n1', 'n2', 'n3', 'n4', 'n5', 'n6', 'n7', 'n8', 'n9', 'c1', 'c2', 'c3', 'c4'] as $f) show($f, $f());
function fx($a, $b = 0, ...$r) {}
function n10() { fx(new D('a'), r1: new D('n1'), b: new D('b'), r2: new D('n2'), z: yield 1); }
function n11() { (new D('o'))->with(new D('1'), new D('2'), new D('3'), new D('4'), k: new D('k'), l: new D('l'), z: yield 1); }
function n12() { (new D('o'))->with(k: new D('k'), z: yield 1); }
function n13($o) { $o->with(new D('p'), k: new D('k'), z: yield 1); }
function n14() { (new D('o'))->with(new D('p'), yield 1); }
echo "\n"; foreach (['n10', 'n11', 'n12', 'n14'] as $f) show($f, $f());
$o = new D('shared'); show('n13', n13($o)); unset($o); echo "\nend";
class M { public $n = 'm'; function __destruct() { echo '~m '; } function __call($m, $a) {} static function __callStatic($m, $a) {}
    function own() { $this->magic(new D('p'), k: new D('k'), z: yield 1); } }
class W extends ArrayObject { function __destruct() { echo '~w '; } function own() { $x = new D('x'); $this->offsetSet(new D('p'), yield 1); } }
function m1() { (new W)->offsetSet(new D('p'), yield 1); }
function m2() { $w = new W; $w->offsetSet(new D('p'), yield 1); }
function m3() { M::magic(new D('p'), k: new D('k'), z: yield 1); }
function m4() { (new M)->a(new D('p'), (new M)->b(new D('q'), yield 1)); }
function m5() { max(new D('p'), yield 1); }
function m6() { call_user_func([new M, 'zz'], new D('p'), yield 1); }
function m7() { $f = [new M, 'zz']; $f(new D('p'), yield 1); }
function m8() { (new M)->a(new D('p'), new Wrap([new D('in')], yield 1)); }
echo "\n"; foreach (['m1', 'm2', 'm3', 'm4', 'm5', 'm6', 'm7', 'm8'] as $f) show($f, $f());
show('ownM', (new M)->own()); show('ownW', (new W)->own());
echo "\nend";
--EXPECT--
mk: ~local ~x1 ~x2 ~use ~this | ~local ~use ~this 
mk2: ~a ~x1 ~x2 ~row ~use ~this | ~a ~row ~use ~this 
mk3: ~a ~x1 ~x2 ~use ~this ~value ~key | ~a ~use ~this ~value ~key 
mk4: [f] ~a ~x1 ~x2 ~use ~this | [f] ~a ~use ~this 
mk5: ~e2 ~a ~x1 ~x2 ~use ~this ~e1 | ~e2 ~a ~use ~this ~e1 
mk6: ~a ~use ~a ~row ~use ~that ~this 
n1: ~recv ~named 
n2: ~arg ~recv ~named 
n3: ~arg ~named ~named2 
n4: ~arg ~named 
n5: ~arg ~recv ~named 
n6: ~arg ~named 
n7: ~q ~i ~r ~p ~o 
n8: ~arg ~x ~named 
n9: ~s1 ~s2 ~s3 
c1: 
c2: 
c3: 
c4: ~in 

n10: ~a ~b ~n1 ~n2 
n11: ~1 ~2 ~3 ~4 ~o ~k ~l 
n12: ~o ~k 
n14: ~p ~o 
n13: ~p ~k 
~shared 
end
m1: ~p ~w 
m2: ~p ~w 
m3: ~p ~k 
m4: ~q ~m ~p ~m 
m5: ~p 
m6: ~p ~m 
m7: ~p ~m 
m8: ~in ~p ~m 
ownM: ~m ~p ~k 
ownW: ~x ~w ~p 

end~msg
