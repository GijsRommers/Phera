--TEST--
Generators that delegate to each other are released from the inside out
--FILE--
<?php
class Noisy { function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
function rows($n) { $own = new Noisy("rows$n"); try { for ($i = 0; $i < $n; $i++) yield $i => new Noisy("value$i"); } finally { echo "[rows] "; } }
function plain($n) { $own = new Noisy("rows$n"); for ($i = 0; $i < $n; $i++) yield $i => new Noisy("value$i"); }
function outer($f) { try { yield from $f(3); } finally { echo '[outer] '; } }
function hold($g, $k) { foreach ($g as $x => $v) if ($x === $k) throw new Exception('e'); }
foreach (['rows', 'plain'] as $f) {
  echo "unset after 1: "; $g = outer($f); $g->current(); unset($g); echo "\n";
  echo "unset after next: "; $g = outer($f); $g->current(); $g->next(); unset($g); echo "\n";
  echo "foreach break: "; foreach (outer($f) as $x => $v) { if ($x) break; } unset($v); echo "\n";
  echo "trace 0: "; try { hold(outer($f), 0); } catch (Exception $e) { echo 'c '; unset($e); } echo "\n";
  echo "trace 1: "; try { hold(outer($f), 1); } catch (Exception $e) { echo 'c '; unset($e); } echo "\n";
  echo "trace 1 kept: "; $g = outer($f); try { hold($g, 1); } catch (Exception $e) { echo 'c '; unset($e); } echo "u "; unset($g); echo "\n";
}
--EXPECT--
unset after 1: [rows] ~rows3 ~value0 [outer] 
unset after next: ~value0 [rows] ~rows3 ~value1 [outer] 
foreach break: ~value0 [rows] ~rows3 [outer] ~value1 
trace 0: c [rows] ~rows3 ~value0 [outer] 
trace 1: ~value0 c [rows] ~rows3 ~value1 [outer] 
trace 1 kept: ~value0 c u [rows] ~rows3 ~value1 [outer] 
unset after 1: ~rows3 ~value0 [outer] 
unset after next: ~value0 ~rows3 ~value1 [outer] 
foreach break: ~value0 ~rows3 [outer] ~value1 
trace 0: c ~rows3 ~value0 [outer] 
trace 1: ~value0 c ~rows3 ~value1 [outer] 
trace 1 kept: ~value0 c u ~rows3 ~value1 [outer]
