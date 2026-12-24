--TEST--
yield from: shared, finished, failed, recursive and silenced delegates
--FILE--
<?php
function leaf($a, $b) { for ($i = $a; $i < $b; $i++) $got[] = yield $i => $i * 10; return json_encode($got ?? []); }
function mid($n) { $r = yield from leaf(0, $n); yield 'mid' => $r; $s = yield from [7, 'k' => 8]; var_dump($s); $t = yield from leaf(5, 5); yield $t; return 'M'; }
function top($n) { yield 'start'; $r = yield from mid($n); yield 'top' => $r; yield from new ArrayIterator(['it' => 1, 'er' => 2]); yield from (function () { yield 'clo'; })(); }
foreach (top(3) as $k => $v) echo "$k=>$v "; echo "\n";
$g = top(2); $i = 0; while ($g->valid()) { echo $g->key(), '=', $g->current(), ' '; $g->send('s' . $i++); } echo "\n";
foreach (iterator_to_array(top(1), false) as $v) echo $v, ' '; echo "\n";
// shared delegates
$shared = leaf(0, 6); $shared->current();
function share($n, $g) { $r = yield from $g; echo "<$n:", $r, '>'; yield "own$n"; }
$a = share('a', $shared); $b = share('b', $shared);
foreach ($a as $v) { echo "a$v "; if ($b->valid()) { echo 'b', $b->current(), ' '; $b->next(); } } while ($b->valid()) { echo 'B', $b->current(), ' '; $b->next(); } echo "\n";
// advancing the delegate from outside
$in = leaf(0, 5); $o = share('o', $in); echo $o->current(), ' '; $in->next(); echo $o->current(), ' '; $o->next(); echo $o->current(), ' '; while ($in->valid()) $in->next(); echo $o->valid() ? $o->current() : 'gone', "\n";
// finished delegate, failed delegate, itself
$done = leaf(0, 1); foreach ($done as $_); try { foreach (share('d', $done) as $v) echo $v, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
function bad() { yield 1; throw new Exception('bad'); } $bad = bad(); try { foreach ($bad as $_); } catch (Exception $e) {}
try { foreach (share('x', $bad) as $v) echo $v; } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
function me() { global $me; yield 1; yield from $me; } $me = me(); try { foreach ($me as $v) echo $v; } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { foreach ((function () { yield from 5; })() as $v); } catch (Error $e) { echo $e->getMessage(), "\n"; }
// recursion through yield from
function walk($t) { if (is_array($t)) { foreach ($t as $s) yield from walk($s); } else yield $t; }
foreach (walk([1, [2, [3, 4], []], 5]) as $k => $v) echo $k, $v, ' '; echo "\n";
function deep($n) { if ($n) yield from deep($n - 1); yield $n; }
$s = 0; foreach (deep(300) as $v) $s += $v; echo $s, "\n";
function hanoi($n, $a, $b, $c) { if ($n) { yield from hanoi($n - 1, $a, $c, $b); yield "$a$b"; yield from hanoi($n - 1, $c, $b, $a); } }
echo implode(' ', iterator_to_array(hanoi(4, 'x', 'y', 'z'), false)), "\n";
// empty arrays and generators
function em() { $x = yield from []; var_dump($x); $y = yield from (function () { return 3; yield; })(); var_dump($y); yield 'one'; } foreach (em() as $v) echo $v, "\n";
// fibers
function fg() { for ($i = 0; $i < 3; $i++) { $x = Fiber::suspend("f$i"); yield "$i$x"; } }
$f = new Fiber(function () { foreach (fg() as $v) echo $v, ' '; $g = (function () { yield from fg(); })(); while ($g->valid()) { echo $g->current(), '; '; $g->next(); } return 'done'; });
$v = $f->start(); while (!$f->isTerminated()) { echo "($v) "; $v = $f->resume('r'); } echo $f->getReturn(), "\n";
// silence
function sil() { yield @$undefined['x']; $q = @(yield 5)[3]; var_dump($q); yield error_reporting() === E_ALL; } foreach (@sil() as $v) var_dump($v);
$g = sil(); @$g->current(); @$g->next(); var_dump($g->current()); echo error_reporting(), "\n";
// native consumers
echo array_sum(iterator_to_array(leaf(0, 4))), ' ', implode(',', [...leaf(1, 4)]), ' ', max(...leaf(1, 4)), ' ', iterator_count(top(2)), "\n";
--EXPECT--
0=>start 0=>0 1=>10 2=>20 mid=>[null,null,null] 0=>7 k=>8 NULL
0=>[] top=>M it=>1 er=>2 0=>clo 
0=start 0=0 1=10 mid=["s1","s2"] 0=7 k=8 NULL
0=[] top=M it=1 er=2 0=clo 
NULL
start 0 [null] 7 8 [] M 1 2 clo 
a0 b0 a20 b20 a40 b40 <a:[null,null,null,null,null,null]>aowna b50 <b:[null,null,null,null,null,null]>Bownb 
0 10 20 40
Generator passed to yield from was aborted without proper return and is unable to continue
ErrorGenerator passed to yield from was aborted without proper return and is unable to continue
1Impossible to yield from the Generator being currently run
Can use "yield from" only with arrays and Traversables
01 02 03 04 05 
45150
xz xy zy xz yx yz xz xy zy zx yx zy xz xy zy
NULL
int(3)
one
(f0) 0r (f1) 1r (f2) 2r (f0) 0r; (f1) 1r; (f2) 2r; done
NULL
int(5)
NULL
bool(true)
int(5)
30719
60 10,20,30 30 NULL
11
