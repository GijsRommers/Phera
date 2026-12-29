--TEST--
foreach over an object whose getIterator() is a generator
--FILE--
<?php
class D { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class Base implements IteratorAggregate {
    protected $rows = [1, 2];
    function getIterator(): Generator { yield static::class; foreach ($this->rows as $k => $v) yield $k => $v; return new D('ret'); }
    function __destruct() { echo '~', static::class, ' '; }
}
class Child extends Base { function __get($n) { return $n; } }
class Opt extends Base { function getIterator(int $a = 4): Generator { yield $a; yield func_num_args(); } }
class Fin extends Base { function getIterator(): Generator { try { yield 1; yield 2; } finally { echo '[fin] '; } } }
class Ref extends Base { function &getIterator(): Generator { foreach ($this->rows as &$v) yield $v; } function sum() { return array_sum($this->rows); } }
class Dep extends Base { #[\Deprecated('old')] function getIterator(): Generator { yield 1; } }
class Nested extends Base { function getIterator(): Generator { foreach (new Child as $v) yield $v; yield from new Child; } }
class Deep implements IteratorAggregate { function __construct(public $in, public $v) {} function getIterator(): Generator { if ($this->in) yield from $this->in; yield $this->v; } }
class Trace extends Base { function getIterator(): Generator { foreach (debug_backtrace() as $f) yield ($f['class'] ?? '') . '|' . $f['function'] . '|' . ($f['line'] ?? '-') . '|' . count($f['args'] ?? []); throw new LogicException('late'); } }
class Statics extends Base { function getIterator(): Generator { static $n = 0; yield ++$n; } }
class Swap implements IteratorAggregate { function getIterator(): Generator { global $s; $s = null; echo 'swapped '; yield 1; echo 'on '; yield 2; } function __destruct() { echo '~swap '; } }

function gen() { yield 1; } foreach (gen() as $_);     // the first generator of the script
foreach (['Base', 'Child', 'Opt', 'Fin', 'Ref', 'Dep', 'Nested', 'Statics', 'Statics'] as $class) {
    echo "$class: "; foreach (new $class as $k => $v) echo $k, '=', $v, ' '; echo "after\n";
    if ($class !== 'Nested') { echo "  break: "; foreach (new $class as $v) { echo $v, ' '; break; } echo "after\n"; }
}
$r = new Ref; foreach ($r as &$v) $v += 10; unset($v); echo $r->sum(), "\n";
$s = new Swap; foreach ($s as $v) { echo $v, ' '; } echo "after\n";
$s = new Child; foreach ($s as $v) { $s = null; echo $v, ' '; } echo "after\n";
function in() { foreach (new Trace as $v) echo $v, "\n"; }
try { in(); } catch (LogicException $e) { echo $e->getMessage(), "\n", str_replace(__DIR__ . '/', '', $e->getTraceAsString()), "\n"; } unset($e); echo "\n";
$d = null; for ($i = 0; $i < 6; $i++) $d = new Deep($d, $i); foreach ($d as $v) echo $v, ' '; echo "\n";
$lazy = (new ReflectionClass(Child::class))->newLazyGhost(function ($o) { echo '[init] '; });
foreach ($lazy as $v) echo $v, ' '; echo "\n"; unset($lazy, $d); echo "\n";
$f = new Fiber(function () { foreach (new class implements IteratorAggregate { function getIterator(): Generator { yield Fiber::suspend('s1'); yield Fiber::suspend('s2'); } } as $v) echo "got $v "; });
echo $f->start(), ' '; echo $f->resume('a'), ' '; $f->resume('b'); echo "\n";
class Cyc implements IteratorAggregate { public $g; function getIterator(): Generator { yield 1; yield 2; } function __destruct() { echo '~cyc '; } }
$c = new Cyc; foreach ($c as $v) { $c->self = $c; break; } unset($c); echo gc_collect_cycles() > 0 ? 'collected' : 'none', "\n";
foreach (new Child as [$a, $b]) { var_dump($a); break; }
function rec($n) { if ($n == 0) { yield 0; return; } foreach (rec($n - 1) as $v) yield $v + 1; } foreach (rec(200) as $v) echo $v, "\n";
--EXPECTF--
Base: 0=Base 0=1 1=2 ~Base ~ret after
  break: Base ~Base after
Child: 0=Child 0=1 1=2 ~Child ~ret after
  break: Child ~Child after
Opt: 0=4 1=0 ~Opt after
  break: 4 ~Opt after
Fin: 0=1 1=2 [fin] ~Fin after
  break: 1 [fin] ~Fin after
Ref: 0=1 1=2 ~Ref after
  break: 1 ~Ref after
Dep: 
Deprecated: Method Dep::getIterator() is deprecated, old in %sget-iterator-is-a-generator.php on line 21
0=1 ~Dep after
  break: 
Deprecated: Method Dep::getIterator() is deprecated, old in %sget-iterator-is-a-generator.php on line 22
1 ~Dep after
Nested: 0=Child 1=1 2=2 ~Child ~ret 0=Child 0=1 1=2 ~Child ~ret ~Nested after
Statics: 0=1 ~Statics after
  break: 2 ~Statics after
Statics: 0=3 ~Statics after
  break: 4 ~Statics after
23
swapped 1 on 2 ~swap after
Child 1 2 ~Child ~ret after
Trace|getIterator|27|0
|in|28|0
~Trace late
#0 get-iterator-is-a-generator.php(27): Trace->getIterator()
#1 get-iterator-is-a-generator.php(28): in()
#2 {main}

0 1 2 3 4 5 
Child [init] 1 2 ~ret 
~Child 
s1 got a s2 got b 

Deprecated: Creation of dynamic property Cyc::$self is deprecated in %sget-iterator-is-a-generator.php on line 35
~cyc collected

Warning: Cannot use string as array in %sget-iterator-is-a-generator.php on line 36

Warning: Cannot use string as array in %sget-iterator-is-a-generator.php on line 36
NULL
~Child 200
~Ref
