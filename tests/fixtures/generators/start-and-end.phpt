--TEST--
How short generators start and end: release order, results, targets and traces
--FILE--
<?php
// How short generators start and end under foreach, next() and getIterator().
class D { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }

function one($d) { yield 'one'; }
function none($d) { if (false) yield 1; }
function last($d) { $x = new D('x'); $y = new D('y'); yield 1 => new D('item'); return new D('ret'); }
function loop($n) { for ($i = 0; $i < $n; $i++) yield $i; }
function kept($a) { yield $a; return $a . '!'; }
function undef() { yield 1; return $nope; }
function &byref(array &$a) { foreach ($a as &$v) yield $v; }
function refvar() { global $value; yield 1; yield 2; }

echo "-- release order\n";
foreach (one(new D('arg')) as $v) echo $v, ' '; echo "after\n";
foreach (none(new D('arg')) as $v) echo $v, ' '; echo "after\n";
foreach (last(new D('arg')) as $k => $v) echo $k, ' ', $v->n, ' '; echo "after\n"; unset($v); echo "unset\n";
$g = last(new D('arg')); foreach ($g as $k => $v) echo $k, ' '; echo "after\n"; $r = $g->getReturn(); unset($v, $g); echo $r->n, "\n"; unset($r); echo "\n";
$g = last(new D('arg')); $g->current(); $g->next(); echo "ended "; var_dump($g->valid(), $g->key(), $g->current()); unset($g); echo "\n";

echo "-- state after the end\n";
$g = kept('a'); foreach ($g as $v) echo $v, ' '; echo $g->getReturn(), "\n";
foreach (['rewind', 'next', 'valid', 'current', 'key'] as $m) { try { var_dump($g->$m()); } catch (Exception $e) { echo $m, ': ', $e->getMessage(), "\n"; } }
try { foreach ($g as $v); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
$g = loop(3); $g->next(); $g->next(); $g->next(); var_dump($g->valid(), $g->send(1), $g->getReturn());
foreach (undef() as $v) echo $v, "\n";
$g = kept('b'); $g->current(); var_dump($g->send('c'), $g->getReturn());

echo "-- targets\n";
$z = 5; $value = &$z; foreach (loop(3) as $value) echo $z, ' '; unset($value); echo "\n";
$kk = 0; $key = &$kk; foreach (loop(2) as $key => $v) echo $kk, ' '; unset($key); echo "\n";
foreach (refvar() as $value) echo $value, ' '; echo $value, "\n";
foreach (loop(2) as [$p]) var_dump($p);
$arr = []; foreach (loop(2) as $arr[]); echo json_encode($arr), "\n";
$a = [1, 2]; foreach (byref($a) as $v) $v++; echo json_encode($a), "\n";
foreach (byref($a) as &$v) $v++; unset($v); echo json_encode($a), "\n";

echo "-- exceptions and traces\n";
function bad($n) { if ($n) yield 1; throw new Exception("bad $n"); }
function where() { try { yield implode(',', array_map(fn($f) => $f['function'] . ':' . ($f['line'] ?? '-'), debug_backtrace())); } finally { echo '[f]'; } }
foreach ([0, 1] as $n) { try { foreach (bad($n) as $v) echo "got $v "; } catch (Exception $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n", str_replace(__DIR__ . '/', '', $e->getTraceAsString()), "\n"; } }
foreach (where()
    as $v) echo $v, "\n";
foreach (where() as $v) { echo $v, "\n"; break; }
echo "\n";

echo "-- getIterator()\n";
class C implements IteratorAggregate {
    public $rows;
    function __construct(array $rows, public string $n = 'c') { $this->rows = $rows; }
    function getIterator(): Iterator { foreach ($this->rows as $k => $v) yield $k => $v; }
    function __destruct() { echo "~{$this->n} "; }
}
class Other implements IteratorAggregate {
    function __construct(public $make) {}
    function getIterator(): Traversable { return ($this->make)(); }
    function __destruct() { echo '~other '; }
}
class Throws implements IteratorAggregate {
    function getIterator(): Iterator { throw new Exception('first'); yield 1; }
    function __destruct() { echo '~throws '; }
}
class Bad implements IteratorAggregate { function getIterator(): Iterator { yield debug_backtrace()[0]['line'] ?? '-'; yield from [7, 8]; } }
$c = new C(['a' => 1, 'b' => 2]);
foreach ($c as $k => $v) { echo "$k=$v "; foreach ($c as $w) echo $w; echo ' '; } echo "\n";
foreach (new C([1, 2], 't') as $v) echo $v, ' '; echo "after\n";
foreach (new C([1, 2], 'b') as $v) { echo $v, ' '; break; } echo "after\n";
foreach (new C([], 'e') as $v) echo $v; echo "after\n";
foreach (new Other(fn() => loop(2)) as $v) echo $v, ' '; echo "after\n";
foreach (new Other(static function () { echo 'start '; yield 1; echo 'on '; yield 2; }) as $v) echo $v, ' '; echo "after\n";
$used = loop(3); $used->next(); try { foreach (new Other(fn() => $used) as $v) echo $v; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
try { foreach (new Throws as $v) echo $v; } catch (Exception $e) { echo $e->getMessage(), "\n", str_replace(__DIR__ . '/', '', $e->getTraceAsString()), "\n"; } unset($e); echo "\n";
foreach (new Bad as $k => $v) echo $k, '=>', $v, ' '; echo "\n";
$z = 1; $q = &$z; foreach ($c as $q) echo $z, ' '; unset($q); echo "\n";
function outer($c) { yield from $c; yield 'x'; } foreach (outer($c) as $k => $v) echo "$k=$v "; echo "\n";
echo implode(',', iterator_to_array($c)), ' ', implode(',', [...$c]), "\n";
$c = null; echo "end\n";
--EXPECTF--
-- release order
one ~arg after
~arg after
1 item ~arg ~x ~y ~ret after
~item unset
1 ~arg ~x ~y after
~item ret
~ret 
~arg ~x ~y ended bool(false)
NULL
NULL
~item ~ret 
-- state after the end
a a!
rewind: Cannot rewind a generator that was already run
NULL
bool(false)
NULL
NULL
Cannot traverse an already closed generator
bool(false)
NULL
NULL
1

Warning: Undefined variable $nope in %sstart-and-end.php on line 10
NULL
string(2) "b!"
-- targets
0 1 2 
0 1 
1 2 2

Warning: Cannot use int as array in %sstart-and-end.php on line 33
NULL

Warning: Cannot use int as array in %sstart-and-end.php on line 33
NULL
[0,1]
[1,2]
[2,3]
-- exceptions and traces
bad 0 39
#0 start-and-end.php(41): bad(0)
#1 {main}
got 1 bad 1 39
#0 start-and-end.php(41): bad(1)
#1 {main}
where:42
[f]where:44
[f]
-- getIterator()
a=1 12 b=2 12 
1 2 ~t after
1 ~b after
~e after
~other 0 1 after
start ~other 1 on 2 after
~other Cannot rewind a generator that was already run
~throws first
#0 start-and-end.php(72): Throws->getIterator()
#1 {main}

0=>73 0=>7 1=>8 
1 2 
a=1 b=2 0=x 
1,2 1,2
~c end
