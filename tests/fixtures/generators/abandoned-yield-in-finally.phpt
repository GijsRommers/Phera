--TEST--
A yield in the finally of a force-closed generator throws after the try block has let go of its values
--FILE--
<?php
class T { function __construct(public string $n, public bool $t = false) {} function __destruct() { echo "~$this->n "; if ($this->t) throw new Exception($this->n); } }
class It extends T implements Iterator { function rewind(): void {} function valid(): bool { return true; } function current(): mixed { return 1; } function key(): mixed { return 0; } function next(): void {} }
function two($a, $b, $c = 0) {}
function y1($t) { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; yield 2; echo 'F2 '; } }
function y2($t) { $x = new T('x', $t); try { two($x, $x, [$x = null, yield 1]); } finally { echo 'F1 '; yield 2; echo 'F2 '; } }
function y3($t) { $a = new T('a', $t); try { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; yield 2; echo 'F2 '; } } finally { echo 'F3 '; echo 'F4 '; } }
function y4($t) { try { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; yield 2; } } catch (Error $e) { echo 'caught '; } finally { echo 'F3 '; echo 'F4 '; } }
function y5($t) { try { foreach (new It('it', $t) as $v) yield $v; } finally { try { echo 'F1 '; yield 2; } catch (Error $e) { echo 'caught '; } echo 'F2 '; } }
function y6($t) { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; yield from [2]; echo 'F2 '; } }
for ($i = 1; $i <= 6; $i++) foreach ([false, true] as $t) { echo "y$i ", $t ? 'throw' : 'quiet', ': '; $g = "y$i"($t); try {
 $g->current(); unset($g); echo 'none'; } catch (Throwable $e) { for (; $e; $e = $e->getPrevious()) echo '{', $e::class, ' ', $e->getMessage(), '}'; } unset($e); echo "\n"; }
--EXPECT--
y1 quiet: ~it F1 {Error Cannot yield from finally in a force-closed generator}
y1 throw: ~it F1 {Error Cannot yield from finally in a force-closed generator}{Exception it}
y2 quiet: ~x F1 {Error Cannot yield from finally in a force-closed generator}
y2 throw: ~x F1 {Error Cannot yield from finally in a force-closed generator}{Exception x}
y3 quiet: ~it F1 F3 F4 ~a {Error Cannot yield from finally in a force-closed generator}
y3 throw: ~it F1 F3 F4 ~a {Exception a}{Error Cannot yield from finally in a force-closed generator}{Exception it}
y4 quiet: ~it F1 caught F3 F4 none
y4 throw: ~it F1 caught F3 F4 {Exception it}
y5 quiet: ~it F1 caught F2 none
y5 throw: ~it F1 caught F2 {Exception it}
y6 quiet: ~it F1 {Error Cannot use "yield from" in a force-closed generator}
y6 throw: ~it F1 {Error Cannot use "yield from" in a force-closed generator}{Exception it}
