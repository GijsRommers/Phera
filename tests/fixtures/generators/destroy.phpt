--TEST--
A generator that is left releases its variables, finally blocks and items in PHP's order
--FILE--
<?php
class Loud { function __construct(public $n) {} function __destruct() { echo "~$this->n "; } }
function hold($n) { $x = new Loud("local$n"); try { yield new Loud("item$n"); echo 'resumed '; yield 2; } finally { echo "fin$n "; } }
foreach (hold(1) as $v) echo 'body '; unset($v); echo "|\n";
foreach (hold(2) as $v) { echo 'body '; break; } unset($v); echo "|\n";
$g = hold(3); $g->current(); $g = null; echo "|\n";
$g = hold(4); $v = $g->current(); $g->next(); echo '. '; unset($v); echo '. '; $g->next(); echo ". "; unset($g); echo "|\n";
function wrap($g) { try { foreach ($g as $v) yield $v; } finally { echo 'wrapfin '; } }
foreach (wrap(hold(5)) as $v) { echo 'b '; } unset($v); echo "|\n";
foreach (wrap(hold(6)) as $v) { break; } echo '. '; unset($v); echo "|\n";
function del($g) { try { yield from $g; } finally { echo 'delfin '; } }
foreach (del(hold(7)) as $v) { break; } echo '. '; unset($v); echo "|\n";
foreach (del(hold(8)) as $v) { echo 'b '; } unset($v); echo "|\n";
$h = hold(9); foreach (del($h) as $v) { break; } echo 'held '; unset($v); unset($h); echo "|\n";
function many() { for ($i = 0; $i < 3; $i++) { $o = new Loud($i); yield $o; } }
foreach (many() as $o) echo "[$o->n] "; unset($o); echo "|\n";
foreach (many() as $k => $o) { echo "[$o->n] "; $o = null; } echo "|\n";
function temp() { yield (new Loud('t'))->n; yield strlen((new Loud('u'))->n); }
foreach (temp() as $x) echo "$x "; echo "|\n";
function ret() { yield 1; return new Loud('ret'); }
foreach (ret() as $x) echo "$x "; echo "|\n";
$g = ret(); foreach ($g as $x); echo 'has '; $g->getReturn(); echo 'still '; unset($g); echo "|\n";
class Evil { function __destruct() { global $eg; echo 'evil:', $eg->current(), ' '; $eg->next(); } }
function evilgen() { $e = new Evil; yield 1; $e = null; yield 2; }
function plain() { yield 'a'; yield 'b'; yield 'c'; }
$eg = plain(); foreach (evilgen() as $v) echo $v, ' '; echo $eg->current(), "|\n";
class ThrowD { function __destruct() { throw new Exception('from destructor'); } }
function tg() { try { $t = new ThrowD; yield 1; $t = null; yield 2; } catch (Exception $e) { echo $e->getMessage(), ' '; yield 3; } }
foreach (tg() as $v) echo $v, ' '; echo "|\n";
function tg2() { $t = new ThrowD; yield 1; } try { foreach (tg2() as $v) echo $v, ' '; } catch (Exception $e) { echo $e->getMessage(), "|\n"; }
// finally that yields or returns, and exit in one
function fy() { try { yield 1; } finally { yield 2; echo 'x '; } } foreach (fy() as $v) echo $v, ' '; $g = fy(); $g->current(); try { unset($g); } catch (Error $e) { echo $e->getMessage(); } echo "|\n";
function fr() { foreach ([1, 2] as $q) { try { yield $q; continue; } finally { echo 'c '; } } try { return 'a'; } finally { return 'b'; } }
$g = fr(); foreach ($g as $v) echo $v; echo $g->getReturn(), "|\n";
$last = hold('L'); $last->current();
function ends() { try { yield 1; exit("bye\n"); } finally { echo 'no'; } } foreach (wrap(ends()) as $v) echo $v;
--EXPECT--
body resumed ~item1 body fin1 ~local1 |
body fin2 ~local2 ~item2 |
fin3 ~local3 ~item3 |
resumed . ~item4 . fin4 ~local4 . |
b resumed ~item5 b fin5 ~local5 wrapfin |
wrapfin fin6 ~local6 . ~item6 |
delfin fin7 ~local7 . ~item7 |
b resumed ~item8 b fin8 ~local8 delfin |
delfin held fin9 ~local9 ~item9 |
[0] ~0 [1] ~1 [2] ~2 |
[0] ~0 [1] ~1 [2] ~2 |
~t t ~u 1 |
1 ~ret |
has still ~ret |
1 evil:a 2 b|
1 from destructor 3 |
1 from destructor|
1 2 x Cannot yield from finally in a force-closed generator|
1c 2c b|
1bye
finL ~localL ~itemL
