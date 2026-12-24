--TEST--
When the last element of a generator that ended is released
--FILE--
<?php
// When the last element of a generator that ended is released.
class Lock { public function __construct(public string $name) {} public function __destruct() { echo "~{$this->name} "; } }
function two(string $n) { yield new Lock("$n-key") => new Lock("{$n}1"); yield new Lock("{$n}2"); echo "[$n ends] "; return new Lock("$n-returned"); }
function numbers(int $n) { for ($i = 0; $i < $n; $i++) yield $i; echo "[numbers end] "; }
function show($v) { echo is_int($v) ? $v : '-', ' '; }
function drain($g) { while ($g->valid()) { show($g->current()); $g->next(); } echo "[drained] "; }

echo "alone: "; $g = two('a'); drain($g); $g->getReturn(); unset($g); echo "\n";
function then() { yield from two('b'); echo "[between] "; yield 7; yield 8; }
echo "then a yield: "; drain(then()); echo "\n";
function last() { yield from two('c'); echo "[between] "; }
echo "then the end: "; $g = last(); drain($g); unset($g); echo "\n";
function numbered() { yield from two('d'); echo "[between] "; yield from numbers(2); echo "[last] "; yield 5; echo "[done] "; }
echo "then a delegate: "; drain(numbered()); echo "\n";
echo "the same in foreach: "; foreach (numbered() as $v) show($v); echo "\n"; unset($v);
function kept() { $r = yield from two('e'); echo "[got {$r->name}] "; yield 1; unset($r); yield 2; }
echo "result: "; drain(kept()); echo "\n";
function outer($inner) { yield from $inner; echo "[between] "; yield 1; echo "[two] "; yield 2; }
echo "held by a variable: "; $inner = two('f'); drain(outer($inner)); echo "[unset] "; unset($inner); echo "\n";
function middle() { yield from two('g'); echo "[middle] "; }
function deep() { yield from middle(); echo "[deep] "; yield 3; }
echo "nested: "; drain(deep()); echo "\n";
function middle2() { yield from two('h'); echo "[middle] "; yield 4; echo "[middle ends] "; }
function deep2() { yield from middle2(); echo "[deep] "; yield 3; }
echo "nested, then a yield: "; drain(deep2()); echo "\n";
function empty_one() { return; yield; }
function through() { yield from two('i'); echo "[between] "; yield from empty_one(); echo "[after empty] "; yield from []; echo "[after array] "; yield from [6]; echo "[after six] "; yield 5; }
echo "empty delegates: "; drain(through()); echo "\n";
echo "shared: "; $inner = two('j'); $x = outer($inner); $y = outer($inner); show($x->current()); show($y->current()); $x->next(); show($y->current()); $y->next(); show($x->current()); $x->next(); $y->next(); echo "[both] "; unset($x); echo "[x] "; unset($y); echo "[y] "; unset($inner); echo "\n";
function own() { yield new Lock('own1'); echo "[first] "; yield from two('k'); echo "[between] "; yield 1; }
echo "after its own: "; drain(own()); echo "\n";
function throws() { yield new Lock('l1'); throw new Exception('stop'); }
function catches() { try { yield from throws(); } catch (Exception $e) { echo "[caught] "; unset($e); echo "[unset] "; } yield 1; }
echo "thrown: "; drain(catches()); echo "\n";
echo "arrays: "; function arrays() { yield from [new Lock('m1'), new Lock('m2')]; echo "[between] "; yield 1; } drain(arrays()); echo "\n";
echo "send: "; function sends() { while (($got = yield) !== null) { show($got); $got = null; } echo "[sent] "; } function sender() { yield from sends(); echo "[between] "; yield 1; } $g = sender(); $g->current(); $g->send(new Lock('n1')); $g->send(5); $g->send(null); echo "[end] "; unset($g); echo "\n";
echo "end\n";
--EXPECT--
alone: - ~a1 ~a-key - [a ends] [drained] ~a2 ~a-returned 
then a yield: - ~b1 ~b-key - [b ends] ~b-returned [between] ~b2 7 8 [drained] 
then the end: - ~c1 ~c-key - [c ends] ~c-returned [between] [drained] ~c2 
then a delegate: - ~d1 ~d-key - [d ends] ~d-returned [between] 0 1 [numbers end] ~d2 [last] 5 [done] [drained] 
the same in foreach: - ~d-key ~d1 - [d ends] ~d-returned [between] 0 1 [numbers end] ~d2 [last] 5 [done] 
result: - ~e1 ~e-key - [e ends] [got e-returned] ~e2 1 ~e-returned 2 [drained] 
held by a variable: - ~f1 ~f-key - [f ends] [between] 1 [two] 2 [drained] [unset] ~f2 ~f-returned 
nested: - ~g1 ~g-key - [g ends] ~g-returned [middle] [deep] ~g2 3 [drained] 
nested, then a yield: - ~h1 ~h-key - [h ends] ~h-returned [middle] ~h2 4 [middle ends] [deep] 3 [drained] 
empty delegates: - ~i1 ~i-key - [i ends] ~i-returned [between] ~i2 [after empty] [after array] 6 [after six] 5 [drained] 
shared: - - ~j1 ~j-key - [j ends] [between] - [between] [two] [both] [x] [y] ~j2 ~j-returned 
after its own: - [first] - ~k1 ~k-key - [k ends] ~own1 ~k-returned [between] ~k2 1 [drained] 
thrown: - ~l1 [caught] [unset] 1 [drained] 
arrays: - - ~m1 [between] ~m2 1 [drained] 
send: - ~n1 5 [sent] [between] [end] 
end
