--TEST--
foreach over an object whose getIterator() returns a generator made elsewhere
--FILE--
<?php
class D { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class Rows implements IteratorAggregate {
    function __construct(public $make, public $name = 'rows') {}
    function getIterator(): Traversable { return ($this->make)(); }
}
class Loud extends Rows { function __destruct() { echo "~{$this->name} "; } }
class Held implements IteratorAggregate { public $g; function __construct($g) { $this->g = $g; } function getIterator(): Traversable { return $this->g; } }
class Chain implements IteratorAggregate { function __construct(public $in) {} function getIterator(): Traversable { return $this->in; } }

$two = function () { yield 'a' => 1; yield 'b' => 2; };
// The first generator of the request.
foreach (new Rows($two) as $k => $v) echo "$k=$v "; echo "\n";
foreach (new Rows($two) as $v) echo "$v "; echo "\n";

$cases = [
    'empty' => function () { echo '[body] '; if (false) yield 1; return 5; },
    'one' => function () { yield 1; },
    'locals' => function () { $l = new D('local'); yield new D('v1'); yield new D('v2'); echo '[last] '; },
    'array' => function () { yield from ['x' => 1, 'y' => 2]; yield 3; },
    'delegate' => function () use ($two) { $r = yield from $two(); yield 'after' => $r; },
    'finally' => function () { try { yield 1; yield 2; } finally { echo '[fin] '; } },
    'sends' => function () { $got = yield 1; var_dump($got); yield 2; },
    'reference' => function &() { $a = [1, 2]; foreach ($a as $k => &$v) yield $k => $v; },
    'calls' => function () { foreach (array_map('strtoupper', ['p', 'q']) as $s) yield strrev($s) => strlen($s); },
    'nested' => function () use ($two) { foreach (new Loud($two, 'inner') as $k => $v) yield "n$k" => $v; },
];
foreach ($cases as $name => $make) {
    echo "$name: "; foreach (new Loud($make) as $k => $v) { echo $k, '=', is_object($v) ? $v->n : $v, ' '; } unset($v); echo "after\n";
    echo '  break: '; foreach (new Loud($make) as $v) { echo is_object($v) ? $v->n : $v, ' '; break; } unset($v); echo "after\n";
}

// Generators that are not at their start.
$check = function ($label, $loop) { echo "$label: "; try { $loop(); echo "done\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' at ', $e->getLine(), "\n"; } };
$g = $two(); $g->current(); $check('at its first', function () use ($g) { foreach (new Held($g) as $v) { echo $v, ' '; } });
$check('closed', function () use ($g) { foreach (new Held($g) as $v) { echo $v, ' '; } });
$g = $two(); $g->next(); $check('went on', function () use ($g) { foreach (new Held($g) as $v) { echo $v, ' '; } });
$g = $two(); $check('twice', function () use ($g) { foreach (new Held($g) as $v) { echo $v, ' '; break; } foreach (new Held($g) as $v) { echo $v, ' '; } });
$self = (function () use (&$self) { foreach (new Held($self) as $v) yield $v; })(); $check('itself', function () use (&$self) { foreach (new Held($self) as $v) echo $v; });
$check('not traversable', function () { foreach (new Rows(fn() => new ArrayObject([1, 2])) as $v) { echo $v, ' '; } });
$check('chain', function () use ($two) { foreach (new Chain(new Chain(new Rows($two))) as $k => $v) { echo "$k=$v "; } });
$check('throws at once', function () { foreach (new Loud(function () { $d = new D('d'); throw new LogicException('early'); yield 1; }) as $v) {} });
$check('throws later', function () { foreach (new Loud(function () { yield 1; throw new LogicException('late'); }) as $v) { echo $v, ' '; } });
$check('by-reference loop', function () use ($two) { foreach (new Rows($two) as &$v) { echo $v; } });
$check('into references', function () use ($two) { $k = $v = null; $rk = &$k; $rv = &$v; foreach (new Rows($two) as $k => $v) { echo $rk, $rv, ' '; } });
$check('global in the body', function () { $GLOBALS['v'] = 0; $f = function () { global $v; $v = 'g'; yield 1; echo $v, ' '; yield 2; }; foreach (new Rows($f) as $GLOBALS['v']) { echo $GLOBALS['v'], ' '; } });

function trace() { foreach (new Rows(function ($a = 1) { echo (new Exception)->getTraceAsString(), "\n"; yield 1; echo (new Exception)->getTraceAsString(), "\n"; }) as $v) { echo "body\n"; } }
ob_start(); trace(); echo str_replace(__FILE__, 'file', ob_get_clean());
$fiber = new Fiber(function () { foreach (new Loud(function () { echo Fiber::suspend('first'), ' '; yield 1; echo Fiber::suspend('second'), ' '; yield 2; }) as $v) { echo $v, ' '; } echo "over\n"; });
echo $fiber->start(), ' '; echo $fiber->resume('A'), ' '; $fiber->resume('B');
function returns() { foreach (new Loud(function () { $d = new D('d'); yield 7; }) as $v) { return $v; } }
echo returns(), "\n";
function outer($two) { foreach (new Rows($two) as $k => $v) { yield $k => $v; foreach (new Rows($two) as $w) yield "$k$v" => $w; } }
foreach (outer($two) as $k => $v) echo "$k=$v "; echo "\n";
for ($i = 0, $sum = 0; $i < 3000; $i++) { foreach (new Rows($two) as $v) $sum += $v; } echo $sum, "\n";
echo implode(',', iterator_to_array(new Rows($two))), ' ', implode(',', [...new Rows($two)]), "\n";
--EXPECT--
a=1 b=2 
1 2 
empty: [body] ~rows after
  break: [body] ~rows after
one: ~rows 0=1 after
  break: ~rows 1 after
locals: ~rows 0=v1 ~v1 1=v2 [last] ~local ~v2 after
  break: ~rows v1 ~local ~v1 after
array: ~rows x=1 y=2 0=3 after
  break: ~rows 1 after
delegate: ~rows a=1 b=2 after= after
  break: ~rows 1 after
finally: ~rows 0=1 1=2 [fin] after
  break: ~rows 1 [fin] after
sends: ~rows 0=1 NULL
1=2 after
  break: ~rows 1 after
reference: ~rows 0=1 1=2 after
  break: ~rows 1 after
calls: ~rows P=1 Q=1 after
  break: ~rows 1 after
nested: ~inner ~rows na=1 nb=2 after
  break: ~inner ~rows 1 after
at its first: 1 2 done
closed: Exception: Cannot traverse an already closed generator at 36
went on: Exception: Cannot rewind a generator that was already run at 37
twice: 1 1 2 done
itself: Error: Cannot resume an already running generator at 39
not traversable: 1 2 done
chain: a=1 b=2 done
throws at once: ~d ~rows LogicException: early at 42
throws later: ~rows 1 LogicException: late at 43
by-reference loop: Exception: You can only iterate a generator by-reference if it declared that it yields by-reference at 44
into references: a1 b2 done
global in the body: 1 1 2 done
#0 file(48): {closure:trace():48}()
#1 file(49): trace()
#2 {main}
body
#0 file(48): {closure:trace():48}()
#1 file(49): trace()
#2 {main}
first A ~rows 1 second B 2 over
~rows ~d 7
a=1 a1=1 a1=2 b=2 b2=1 b2=2 
9000
1,2 1,2
