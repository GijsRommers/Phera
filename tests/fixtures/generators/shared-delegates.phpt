--TEST--
Generators delegated to by several generators
--FILE--
<?php
// Generators that share a delegate, each asked in turn, on every level of a chain.
function leaf($n) { for ($i = 1; $i <= $n; $i++) { $got = yield "leaf$i"; if ($got) echo "[leaf got $got]"; } return 'leaf done'; }
function via($name, $inner) { try { $r = yield from $inner; echo "[$name: $r]"; yield "$name after"; return "$name done"; } finally { echo "[$name finally]"; } }
function show($label, $g) { echo $label, ': ', $g->valid() ? $g->key() . '=>' . $g->current() : 'ended ' . $g->getReturn(), "\n"; }
$leaf = leaf(3);
$a = via('a', $leaf); $b = via('b', $leaf); $aa = via('aa', $a); $bb = via('bb', $b); $ab = via('ab', $a);
foreach ([$aa, $bb, $ab, $a, $b, $leaf] as $i => $g) show($i, $g);
$aa->next(); show('aa', $aa); show('bb', $bb);
$bb->send('from bb'); show('bb', $bb); show('ab', $ab);
$ab->next(); show('ab', $ab); show('bb', $bb); show('aa', $aa); show('leaf', $leaf);
$bb->next(); show('bb', $bb); show('a', $a);
$ab->next(); show('ab', $ab); show('aa', $aa);
$aa->next(); show('aa', $aa); $aa->next(); show('aa', $aa); $bb->next(); show('bb', $bb);
unset($a, $b, $aa, $bb, $ab, $g); echo "\n";
// A delegate that a loop started, and that another generator then takes over.
$leaf = leaf(4);
foreach (via('first', $leaf) as $v) { echo $v, ' '; if ($v === 'leaf2') break; }
$second = via('second', $leaf);
foreach (via('third', $second) as $k => $v) echo "$k=>$v ";
unset($v); echo "\n";
function chain($n) { if ($n) { $r = yield from chain($n - 1); yield "$n($r)"; } else { yield 0; } return $n; }
foreach (chain(6) as $k => $v) echo "$k=>$v ";
echo "\n";
function failing($n) { try { if ($n) yield from failing($n - 1); else { yield 'x'; throw new Exception('deep'); } } catch (Exception $e) { yield "caught at $n"; if ($n < 3) throw $e; } }
foreach (failing(5) as $v) echo $v, ' ';
echo "\n";
--EXPECT--
0: 0=>leaf1
1: 0=>leaf1
2: 0=>leaf1
3: 0=>leaf1
4: 0=>leaf1
5: 0=>leaf1
aa: 1=>leaf2
bb: 1=>leaf2
[leaf got from bb]bb: 2=>leaf3
ab: 2=>leaf3
[a: leaf done]ab: 0=>a after
bb: =>leaf3
aa: 0=>a after
leaf: ended leaf done
[b: leaf done]bb: 0=>b after
a: 0=>a after
[a finally][ab: a done]ab: 0=>ab after
aa: =>a after
[aa: a done]aa: 0=>aa after
[aa finally]aa: ended aa done
[b finally][bb: b done]bb: 0=>bb after
[bb finally][ab finally]
leaf1 leaf2 [first finally]1=>leaf2 2=>leaf3 3=>leaf4 [second: leaf done]0=>second after [second finally][third: second done]0=>third after [third finally]
0=>0 0=>1(0) 0=>2(1) 0=>3(2) 0=>4(3) 0=>5(4) 0=>6(5) 
x caught at 0 caught at 1 caught at 2 caught at 3
