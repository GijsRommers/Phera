--TEST--
Exceptions that leave functions with running generators
--FILE--
<?php
// Exceptions that leave functions with running generators, and generators that throw.
class Noisy { function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
function rows($n, $fail = -1) {
    $own = new Noisy("rows$n");
    try { for ($i = 0; $i < $n; $i++) { if ($i === $fail) throw new RuntimeException("row $i"); yield $i => new Noisy("value$i"); } }
    finally { echo "[rows $n done] "; }
    return $n;
}
function outer($n, $fail) { try { $r = yield from rows($n, $fail); echo "result $r "; } catch (LogicException $e) { echo 'wrong '; } finally { echo '[outer] '; } yield 'x' => 'tail'; }
function consume($g, $stop) { $local = new Noisy('local'); foreach ($g as $k => $v) { echo $k, ' '; if ($k === $stop) throw new Exception("stopped at $k"); } return 'all'; }
foreach ([[3, -1, -1], [3, 1, -1], [3, -1, 1], [2, -1, 'x'], [1, 0, -1]] as [$n, $fail, $stop]) {
    foreach (['rows', 'outer'] as $f) {
        echo "$f $n $fail $stop: ";
        try { echo consume($f($n, $fail), $stop); } catch (Exception $e) { echo get_class($e), ' ', $e->getMessage(), ' ', $e->getLine(), ' ', count($e->getTrace()); unset($e); }
        echo "\n";
    }
}
function catches() { while (true) { try { $x = yield; echo "got $x "; if ($x === 3) throw new Exception('own'); } catch (Exception $e) { echo 'caught ', $e->getMessage(), ' '; } finally { echo 'f '; } } }
$g = catches(); $g->current(); $g->send(1); $g->throw(new Exception('in')); $g->send(3); $g->send(4); unset($g); echo "\n";
function loop() { foreach ([1, 2, 3] as $i) { try { foreach (rows(2) as $v) { if ($i === 2) throw new Exception("i$i"); } } catch (Exception $e) { echo $e->getMessage(), ' '; unset($e); } yield $i; } }
foreach (loop() as $v) echo "= $v\n";
function deep($g) { return $g->current(); }
function bad() { throw new DomainException('first'); yield; }
try { deep(bad()); } catch (DomainException $e) { echo $e->getTraceAsString(), "\n"; }
$g = bad(); try { $g->next(); } catch (DomainException $e) { echo 'next '; } var_dump($g->valid()); try { foreach ($g as $v); echo "nothing\n"; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
function calls() { foreach ([1, 0] as $d) { try { yield half($d); } catch (DivisionByZeroError $e) { yield $e->getMessage() . ' in ' . $e->getTrace()[1]['function']; } } }
function half($d) { return intdiv(4, $d); }
foreach (calls() as $v) echo $v, ' '; echo "\n";
--EXPECTF--
rows 3 -1 -1: 0 ~value0 1 ~value1 2 [rows 3 done] ~rows3 ~local ~value2 all
outer 3 -1 -1: 0 ~value0 1 ~value1 2 [rows 3 done] ~rows3 result 3 [outer] ~value2 x ~local all
rows 3 1 -1: 0 [rows 3 done] ~rows3 ~local RuntimeException row 1 6 2~value0 
outer 3 1 -1: 0 [rows 3 done] ~rows3 [outer] ~local ~value0 RuntimeException row 1 6 3
rows 3 -1 1: 0 ~value0 1 ~local Exception stopped at 1 11 1[rows 3 done] ~rows3 ~value1 
outer 3 -1 1: 0 ~value0 1 ~local Exception stopped at 1 11 1[rows 3 done] ~rows3 ~value1 [outer] 
rows 2 -1 x: 0 ~value0 1 [rows 2 done] ~rows2 ~local ~value1 all
outer 2 -1 x: 0 ~value0 1 [rows 2 done] ~rows2 result 2 [outer] ~value1 x ~local Exception stopped at x 11 1
rows 1 0 -1: [rows 1 done] ~rows1 ~local RuntimeException row 0 6 2
outer 1 0 -1: [rows 1 done] ~rows1 [outer] ~local RuntimeException row 0 6 3
got 1 f caught in f got 3 caught own f got 4 f f 
~value0 [rows 2 done] ~rows2 = 1
~value1 [rows 2 done] ~rows2 i2 = 2
~value0 ~value0 [rows 2 done] ~rows2 = 3
~value1 #0 [internal function]: bad()
#1 %s(23): Generator->current()
#2 %s(25): deep(Object(Generator))
#3 {main}
next bool(false)
Cannot traverse an already closed generator
4 Division by zero in half
