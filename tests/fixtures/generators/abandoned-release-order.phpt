--TEST--
What an abandoned generator releases, in order
--FILE--
<?php
// What an abandoned generator releases, in order.
class C {
    public $rows = [1, 2];
    function __construct(public string $n) {}
    function __destruct() { echo '~', $this->n ?? 'unmade', ' '; }
    function gen() { yield 1; yield 2; }
    function with(...$a) {}
}
class Agg extends C implements IteratorAggregate { function getIterator(): Iterator { yield 1; yield 2; } }
class It extends C implements Iterator {
    private $i = 0;
    function current(): mixed { return $this->i; } function key(): mixed { return $this->i; }
    function next(): void { $this->i++; } function valid(): bool { return $this->i < 3; } function rewind(): void { $this->i = 0; }
}
class AggIt extends C implements IteratorAggregate { function getIterator(): Iterator { return new It('made'); } }
class Plain { function __destruct() { echo '~plain '; } }
class M extends C {
    function overGenerator() { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield $v; }
    function overObject() { $a = new C('a'); foreach (new C('props') as $v) yield $v; }
    function overIterator() { $a = new C('a'); foreach (new It('it') as $v) yield $v; }
    function overAggregate() { $a = new C('a'); foreach (new Agg('agg') as $v) yield $v; }
    function overAggIt() { $a = new C('a'); foreach (new AggIt('aggit') as $v) yield $v; }
    function overArray() { $a = new C('a'); foreach ([new C('e1'), new C('e2')] as $v) yield 1; }
    function overNative() { $a = new C('a'); foreach (new ArrayIterator([new C('n1')]) as $v) yield 1; }
    function overStorage() { $a = new C('a'); $s = new SplObjectStorage; $s[new C('st')] = 1; foreach ($s as $v) { unset($s, $v); yield 1; } }
    function overRef() { $a = new C('a'); $l = [new C('r1')]; foreach ($l as &$v) yield 1; }
    function nested() { $a = new C('a'); foreach ((new C('outer'))->gen() as $v) foreach ((new C('inner'))->gen() as $w) yield $w; }
    function two() { foreach ((new C('outer'))->gen() as $v) { $b = new C('b'); foreach (new It('it') as $w) yield $w; } }
    function temp() { $a = new C('a'); return [new C('t1'), yield 1, new C('t2')]; }
    function call() { $a = new C('a'); return max(new C('arg'), yield 1); }
    function methodCall() { $a = new C('a'); return (new C('recv'))->with(new C('arg'), yield 1); }
    function creating() { $a = new C('a'); return new Agg(yield 1); }
    function nestedCalls() { $a = new C('a'); return (new C('r1'))->with(new C('f1'), (new C('r2'))->with(new C('g1'), new C('g2'), yield 1), new C('f2')); }
    function callInLoop() { foreach ((new C('inner'))->gen() as $v) { $a = new C('a'); $this->with(new C('arg'), yield $v); } }
    function noConstructor() { $a = new C('a'); return new Plain(new C('arg'), yield 1); }
    function named() { $a = new C('a'); return $this->with(new C('arg'), key: new C('named'), last: yield 1); }
    function dynamic() { $n = 'made'; $$n = new C('dynamic'); $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield $v; }
    function extra($p) { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield $v; }
    function from() { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield from (new C('from'))->gen(); }
    function outsideFinally() { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) { try { echo ''; } finally { } yield $v; } }
    function silenced() { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) @$x[yield $v]; }
    function yielded() { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield new C('key') => new C('value'); }
}
$cases = array_diff(get_class_methods('M'), ['__construct', '__destruct', 'gen', 'with']);
foreach ($cases as $case) { echo "$case: "; foreach ((new M('this'))->$case(new C('p'), new C('x1'), new C('x2')) as $_) break; unset($_); echo "| "; $g = (new M('this'))->$case(new C('p')); $g->current(); $g = null; echo "\n"; }
echo 'closure: '; $use = new C('use');
$g = (function () use ($use) { $a = new C('a'); foreach ((new C('inner'))->gen() as $v) yield $v; })->bindTo(new C('bound'), C::class)(); unset($use); $g->current(); unset($g); echo "\n";
echo 'nested call: '; foreach ((function () { $a = new C('a'); foreach ((new M('m'))->overGenerator() as $v) yield $v; })() as $_) break; echo "\n";
echo 'at the end: '; $g = (new M('this'))->overIterator(); $g->current();
--EXPECT--
overGenerator: ~a ~this ~p ~x1 ~x2 ~inner | ~a ~this ~p ~inner 
overObject: ~a ~this ~p ~x1 ~x2 ~props | ~a ~this ~p ~props 
overIterator: ~a ~this ~p ~x1 ~x2 ~it | ~a ~this ~p ~it 
overAggregate: ~a ~this ~p ~x1 ~x2 ~agg | ~a ~this ~p ~agg 
overAggIt: ~aggit ~a ~this ~p ~x1 ~x2 ~made | ~aggit ~a ~this ~p ~made 
overArray: ~a ~this ~p ~x1 ~x2 ~e1 ~e2 | ~a ~this ~p ~e1 ~e2 
overNative: ~a ~this ~p ~x1 ~x2 ~n1 | ~a ~this ~p ~n1 
overStorage: ~a ~this ~p ~x1 ~x2 ~st | ~a ~this ~p ~st 
overRef: ~a ~this ~p ~x1 ~x2 ~r1 | ~a ~this ~p ~r1 
nested: ~a ~this ~p ~x1 ~x2 ~outer ~inner | ~a ~this ~p ~outer ~inner 
two: ~b ~this ~p ~x1 ~x2 ~outer ~it | ~b ~this ~p ~outer ~it 
temp: ~a ~this ~p ~x1 ~x2 ~t1 | ~a ~this ~p ~t1 
call: ~a ~this ~p ~x1 ~x2 ~arg | ~a ~this ~p ~arg 
methodCall: ~a ~this ~p ~x1 ~x2 ~arg ~recv | ~a ~this ~p ~arg ~recv 
creating: ~a ~this ~p ~x1 ~x2 | ~a ~this ~p 
nestedCalls: ~a ~this ~p ~x1 ~x2 ~g1 ~g2 ~r2 ~f1 ~r1 | ~a ~this ~p ~g1 ~g2 ~r2 ~f1 ~r1 
callInLoop: ~a ~this ~p ~x1 ~x2 ~arg ~inner | ~a ~this ~p ~arg ~inner 
noConstructor: ~a ~this ~p ~x1 ~x2 ~arg | ~a ~this ~p ~arg 
named: ~a ~this ~p ~x1 ~x2 ~arg ~named | ~a ~this ~p ~arg ~named 
dynamic: ~dynamic ~a ~this ~p ~x1 ~x2 ~inner | ~dynamic ~a ~this ~p ~inner 
extra: ~p ~a ~this ~x1 ~x2 ~inner | ~p ~a ~this ~inner 
from: ~from ~a ~this ~p ~x1 ~x2 ~inner | ~from ~a ~this ~p ~inner 
outsideFinally: ~a ~this ~p ~x1 ~x2 ~inner | ~a ~this ~p ~inner 
silenced: ~a ~this ~p ~x1 ~x2 ~inner | ~a ~this ~p ~inner 
yielded: ~a ~this ~p ~x1 ~x2 ~inner ~key ~value | ~a ~this ~p ~inner ~value ~key 
closure: ~a ~inner ~use ~bound 
nested call: ~a ~a ~m ~inner 
at the end: ~a ~this ~it
