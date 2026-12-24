--TEST--
The methods of a generator, called by hand
--FILE--
<?php
function show($x) { echo str_replace("\n", '', var_export($x, true)), ' '; }
function id($x) { return $x; }
function m() { try { $x = yield 'a' => 1; show($x); $y = yield 'b' => id(2); show($y); $z = yield 3; show($z); return id('r'); } finally { echo '[f]'; } }
$g = m();
show($g->current()); show($g->key()); show($g->send('S')); show($g->key()); $g->next(); show($g->current()); show($g->key());
show($g->valid()); show($g->send('last')); show($g->valid()); show($g->current()); show($g->key()); $g->next(); show($g->send(1)); show($g->getReturn());
echo "\n";
$g = m(); show($g->send('first')); show($g->current()); echo "\n"; unset($g); echo "\n";
$g = m(); $g->next(); show($g->current()); $g = null; echo "\n";
$g = m(); $g->rewind(); $g->rewind(); show($g->key()); $g->next(); try { $g->rewind(); } catch (Exception $e) { echo $e->getMessage(); } echo "\n";
unset($g); echo "\n";
// temporaries as receivers
show(m()->current()); echo "\n"; show(m()->valid()); echo "\n"; show(m()->send(4)); echo "\n";
// send in a while loop
function avg() { $s = $n = 0; $x = yield; while ($x !== null) { $s += $x; $n++; $x = yield $s / $n; } return $n; }
$g = avg(); $g->current(); foreach ([1, 2, 6] as $v) show($g->send($v)); $g->send(null); show($g->getReturn()); echo "\n";
// reference that is sent
function keep() { $a = []; while (true) { $a[] = yield $a; } }
$k = keep(); $k->current(); $v = [1]; $r = &$v; show($k->send($r)); $r[] = 2; show($k->send($v)); echo "\n";
// result unused, result used, in expressions
function ex() { $r = (yield 1) + (yield 2); echo "r$r "; echo id(yield 3), ' '; $q = [yield 4, yield 5]; echo json_encode($q); if (yield 6) echo 'yes'; else echo 'no'; }
$g = ex(); for ($i = 10; $g->valid(); $i++) { show($g->current()); $g->send($i); } echo "\n";
// by-ref generator
function &br(array &$a) { foreach ($a as $k => &$v) yield $k => $v; }
$d = [1, 2, 3]; foreach (br($d) as &$v) $v *= 10; unset($v); foreach (br($d) as $k => $v) echo "$k$v "; $g = br($d); show($g->current()); $g->next(); show($g->current()); echo "\n";
// calling the wrong way
$g = m(); try { $g->send(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { $g->current(1); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { $g->nope(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$f = $g->current(...); show($f()); show(call_user_func([$g, 'key'])); $n = 'next'; $g->$n(); show($g->current()); echo "\n";
// self resume
function selfish() { global $self; try { $self->next(); } catch (Error $e) { echo $e->getMessage(), "\n"; } yield 1; try { foreach ($self as $q) echo 'x'; } catch (Error $e) { echo $e->getMessage(), "\n"; } yield 2; }
$self = selfish(); foreach ($self as $v) show($v); echo "\n";
--EXPECTF--
1 'a' 'S' 2 'b' NULL 3 0 true 'last' [f]NULL false NULL NULL NULL 'r' 
'first' 2 2 
[f]
NULL 2 [f]
'a' NULL Cannot rewind a generator that was already run
[f]
[f]1 
[f]true 
4 [f]2 
1 1.5 3 3 
array (  0 =>   array (    0 => 1,  ),) array (  0 =>   array (    0 => 1,  ),  1 =>   array (    0 => 1,    1 => 2,  ),) 
1 2 r21 3 12 4 5 [13,14]6 yes
010 120 230 10 20 
Generator::send() expects exactly 1 argument, 0 given
Generator::current() expects exactly 0 arguments, 1 given
Call to undefined method Generator::nope()
1 'a' NULL 2 
Cannot resume an already running generator
1 
Fatal error: Uncaught Exception: Cannot rewind a generator that was already run in %s:33
Stack trace:
#0 %s(34): selfish()
#1 {main}
  thrown in %s on line 33
[f]
