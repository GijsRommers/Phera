--TEST--
Exceptions in and through generators, with their traces
--FILE--
<?php
function boom($m) { throw new RuntimeException($m); }
function thrower($n) { try { for ($i = 0; ; $i++) { if ($i == $n) boom("at $i"); yield $i; } } finally { echo '[fin]'; } }
function through($g) { try { foreach ($g as $k => $v) yield $k => $v; } finally { echo '[through]'; } }
function catching($g) { try { foreach ($g as $v) yield $v; } catch (RuntimeException $e) { echo '[', $e->getMessage(), ' line ', $e->getLine(), ']'; yield 'caught'; } yield 'after'; }
function out($e) { echo get_class($e), ':', $e->getMessage(), ' @', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
$g = through(thrower(2));
try { foreach ($g as $v) echo $v, ' '; } catch (Exception $e) { out($e); }
var_dump($g->valid(), $g->current()); try { $g->getReturn(); } catch (Exception $e) { out($e); }
foreach (catching(through(thrower(1))) as $v) echo $v, ' '; echo "\n";
// methods
$g = through(thrower(1));
try { echo $g->current(), ' '; $g->next(); } catch (Exception $e) { out($e); }
$g = through(thrower(0)); try { $g->valid(); } catch (Exception $e) { out($e); }
$g = through(thrower(0)); try { $g->rewind(); } catch (Exception $e) { out($e); }
$g = thrower(1); $g->current(); try { $g->send('x'); } catch (Exception $e) { out($e); }
// throw()
function resist() { while (true) { try { $x = yield 'w'; echo "got $x "; } catch (Exception $e) { echo '<', $e->getMessage(), '>'; $r = yield 'in catch'; echo "r=$r "; } } }
$g = resist(); $g->current(); echo $g->throw(new Exception('one')), ' '; echo $g->send('two'), ' '; echo $g->send('three'), ' '; $g->next(); echo $g->throw(new Exception('four')), "\n";
$g = thrower(5); try { $g->throw(new LogicException('early')); } catch (Exception $e) { out($e); }
// yield from
function inner($n) { try { yield 1; yield 2; if ($n) boom('inner'); return 'ret'; } finally { echo '[inner]'; } }
function outer($n) { try { $r = yield from inner($n); echo "($r)"; yield 3; } catch (Exception $e) { echo '(', $e->getMessage(), ')'; out($e); yield 'handled'; } }
foreach (outer(0) as $k => $v) echo $k, '=', $v, ' '; echo "\n";
foreach (outer(1) as $k => $v) echo $k, '=', $v, ' '; echo "\n";
function outer2($n) { yield 0; yield from inner($n); }
function outer3($n) { yield from outer2($n); }
$g = outer3(1); try { foreach ($g as $v) echo $v, ' '; } catch (Exception $e) { out($e); }
$g = outer3(1); try { while ($g->valid()) { echo $g->current(), ' '; $g->next(); } } catch (Exception $e) { out($e); }
$g = outer3(0); echo $g->current(); $g->next(); echo $g->current(); try { $g->throw(new Exception('into')); } catch (Exception $e) { out($e); }
// exceptions from the consumer's body
try { foreach (thrower(9) as $v) { if ($v == 2) boom('body'); } } catch (Exception $e) { out($e); }
$g = through(thrower(9)); foreach ($g as $v) if ($v == 1) break; unset($g); echo "\n";
// trace from inside
function tracer($a) { yield (new Exception)->getTraceAsString(); $b = (fn($q) => debug_backtrace())('arg'); yield implode(',', array_map(fn($f) => ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . ':' . ($f['line'] ?? '-') . '(' . count($f['args'] ?? []) . ')', $b)); }
function deleg($g) { yield from $g; }
foreach (tracer(1) as $t) echo $t, "\n";
$g = tracer(2); while ($g->valid()) { echo $g->current(), "\n"; $g->next(); }
foreach (deleg(deleg(tracer(3))) as $t) echo $t, "\n";
$g = deleg(deleg(tracer(4))); echo $g->current(), "\n"; $g->send('sent value'); echo $g->current(), "\n"; $g->next(); var_dump($g->valid());
// errors
function typed(int $x): Generator { yield strlen($x); yield intdiv($x, 0); }
try { foreach (typed(5) as $v) echo $v; } catch (Error $e) { out($e); }
function wrongkey() { yield [1] => 2; } foreach (wrongkey() as $k => $v) echo json_encode($k); echo "\n";
foreach (thrower(3) as $v) echo $v;
--EXPECTF--
0 1 [fin][through]RuntimeException:at 2 @2
#0 %s(3): boom('at 2')
#1 %s(4): thrower(2)
#2 %s(8): through(Object(Generator))
#3 {main}
bool(false)
NULL
Exception:Cannot get return value of a generator that hasn't returned @9
#0 %s(9): Generator->getReturn()
#1 {main}
0 [fin][through][at 1 line 2]caught after 
0 [fin][through]RuntimeException:at 1 @2
#0 %s(3): boom('at 1')
#1 %s(4): thrower(1)
#2 [internal function]: through(Object(Generator))
#3 %s(13): Generator->next()
#4 {main}
[fin][through]RuntimeException:at 0 @2
#0 %s(3): boom('at 0')
#1 %s(4): thrower(0)
#2 [internal function]: through(Object(Generator))
#3 %s(14): Generator->valid()
#4 {main}
[fin][through]RuntimeException:at 0 @2
#0 %s(3): boom('at 0')
#1 %s(4): thrower(0)
#2 [internal function]: through(Object(Generator))
#3 %s(15): Generator->rewind()
#4 {main}
[fin]RuntimeException:at 1 @2
#0 %s(3): boom('at 1')
#1 [internal function]: thrower(1)
#2 %s(16): Generator->send('x')
#3 {main}
<one>in catch r=two w got three w got  <four>in catch
[fin]LogicException:early @20
#0 {main}
0=1 1=2 [inner](ret)0=3 
0=1 1=2 [inner](inner)RuntimeException:inner @2
#0 %s(22): boom('inner')
#1 %s(23): inner(1)
#2 %s(25): outer(1)
#3 {main}
0=handled 
0 1 2 [inner]RuntimeException:inner @2
#0 %s(22): boom('inner')
#1 %s(26): inner(1)
#2 %s(27): outer2(1)
#3 %s(28): outer3(1)
#4 {main}
0 1 2 [inner]RuntimeException:inner @2
#0 %s(22): boom('inner')
#1 %s(26): inner(1)
#2 %s(27): outer2(1)
#3 [internal function]: outer3(1)
#4 %s(29): Generator->next()
#5 {main}
01[inner]Exception:into @30
#0 {main}
[fin]RuntimeException:body @2
#0 %s(32): boom('body')
#1 {main}
[through][fin]
#0 %s(37): tracer(1)
#1 {main}
{closure:tracer():35}:35(1),tracer:37(1)
#0 [internal function]: tracer(2)
#1 %s(38): Generator->valid()
#2 {main}
{closure:tracer():35}:35(1),tracer:-(1),Generator->next:38(0)
#0 %s(36): tracer(3)
#1 %s(36): deleg(Object(Generator))
#2 %s(39): deleg(Object(Generator))
#3 {main}
{closure:tracer():35}:35(1),tracer:36(1),deleg:36(1),deleg:39(1)
#0 %s(36): tracer(4)
#1 %s(36): deleg(Object(Generator))
#2 [internal function]: deleg(Object(Generator))
#3 %s(40): Generator->current()
#4 {main}
{closure:tracer():35}:35(1),tracer:36(1),deleg:36(1),deleg:-(1),Generator->send:40(1)
bool(false)
1DivisionByZeroError:Division by zero @42
#0 %s(42): intdiv(5, 0)
#1 %s(43): typed(5)
#2 {main}
[1]
012[fin]
Fatal error: Uncaught RuntimeException: at 3 in %s:2
Stack trace:
#0 %s(3): boom('at 3')
#1 %s(45): thrower(3)
#2 {main}
  thrown in %s on line 2
