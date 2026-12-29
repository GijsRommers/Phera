--TEST--
An abandoned generator ends an object that only the values of one try block own, before its finally
--FILE--
<?php
class T { public $o; function __construct(public string $n, public bool $t = false) {} function __destruct() { echo "~$this->n "; if ($this->t) throw new Exception($this->n); }
 function g() { $a = $this; try { yield 1; } finally { echo 'F1 '; echo 'F2 '; } }
 function gi() { $a = $this; $b = new T('b'); try { yield $b; } finally { echo 'F1 '; echo 'F2 '; } }
 function gq() { $a = $this; try { yield $this; } finally { echo 'F1 '; echo 'F2 '; } }
 function gr() { $a = $this; $l = [$this]; try { try { yield $this; } finally { echo 'F1 '; echo 'F2 '; } } finally { echo 'F3 '; echo 'F4 '; } } }
class It extends T implements Iterator { function rewind(): void {} function valid(): bool { return true; } function current(): mixed { return 1; } function key(): mixed { return 0; } function next(): void {} }
class Ag extends T implements IteratorAggregate { function getIterator(): Iterator { return new It($this->n . 'i', $this->t); } }
function two($a, $b, $c = 0) {}
function a1($t) { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; echo 'F2 '; } }
function a2($t) { try { foreach (new Ag('ag', $t) as $v) yield $v; } finally { echo 'F1 '; echo 'F2 '; } }
function a3($t) { try { $x = new T('x', $t); two($x, $x, [yield 1, $x = null]); } finally { echo 'F1 '; echo 'F2 '; } }
function a4($t) { $x = new T('x', $t); try { two($x, $x, [$x = null, yield 1]); } finally { echo 'F1 '; echo 'F2 '; } }
function a5($t) { $x = new T('x', $t); try { two([$x], [$x], [$x = null, yield 1]); } finally { echo 'F1 '; echo 'F2 '; } }
function a6($t) { try { foreach ([new T('e', $t)] as $v) { $v = null; yield 1; } } finally { echo 'F1 '; echo 'F2 '; } }
function a7($t) { try { try { foreach (new It('it', $t) as $v) yield $v; } finally { echo 'F1 '; echo 'F2 '; } } finally { echo 'F3 '; echo 'F4 '; } }
function a8($t) { $o = new T('o', $t); $o2 = $o; try { yield 1; } finally { echo 'F1 '; echo 'F2 '; } }
function a9($t) { $o = new T('o', $t); try { yield $o; } finally { echo 'F1 '; echo 'F2 '; } }
function a10($t) { $o = new T('o', $t); $p = new T('p'); try { yield $o => $o; } finally { echo 'F1 '; echo 'F2 '; } }
function a11($t) { $x = new T('x', $t); $h = [$x, [$x]]; try { yield [$x]; } finally { echo 'F1 '; echo 'F2 '; } }
function a12($t) { return (new T('this', $t))->g(); }
function a13($t) { return (new T('this', $t))->gi(); }
function a14($t) { return (new T('this', $t))->gq(); }
function a15($t) { return (new T('this', $t))->gr(); }
function a16($t) { $u = new T('use', $t); return (function () use ($u) { $w = $u; try { yield $u; } finally { echo 'F1 '; echo 'F2 '; } })(); }
function a17($t) { try { foreach (new It('it', $t) as $v) { try { foreach (new It('in', $t) as $w) yield $w; } finally { echo 'F1 '; echo 'F2 '; } } } finally { echo 'F3 '; echo 'F4 '; } }
function a18($t) { foreach (new It('it', $t) as $v) { try { yield 1; } finally { echo 'F1 '; echo 'F2 '; } } }
function a19($t) { $i = new It('it', $t); try { foreach ($i as $v) { $i = null; yield 1; } } finally { echo 'F1 '; echo 'F2 '; } }
function a20($t) { $r = [new T('e', $t)]; try { foreach ($r as &$v) { $q = 1; yield 1; } } finally { echo 'F1 '; unset($r, $v); echo 'F2 '; } }
function a21($t) { $u = new T('use', $t); return (function () use ($u) { $w = $u; $i = new T('item'); try { yield $i; } finally { echo 'F1 '; echo 'F2 '; } })(); }
function a22($t) { $k = new T('key', $t); $v = new T('value'); $k2 = $k; try { yield $k => $v; } finally { echo 'F1 '; echo 'F2 '; } }
function a23($t) { $x = new T('x', $t); try { two(...[$x, $x], c: [$x = null, yield 1]); } finally { echo 'F1 '; echo 'F2 '; } }
function a24($t) { $x = new T('x', $t); $x->o = new T('inner'); $y = $x->o; try { two($x, $y, [$x = $y = null, yield 1]); } finally { echo 'F1 '; echo 'F2 '; } }
for ($i = 1; $i <= 24; $i++) foreach ([false, true] as $t) { echo "a$i ", $t ? 'throw' : 'quiet', ': '; $g = "a$i"($t); try {
 $g->current(); unset($g); echo 'none'; } catch (Throwable $e) { for (; $e; $e = $e->getPrevious()) echo '{', $e->getMessage(), '}'; } unset($e); echo "\n"; }
--EXPECT--
a1 quiet: ~it F1 F2 none
a1 throw: ~it F1 F2 {it}
a2 quiet: ~ag ~agi F1 F2 none
a2 throw: ~ag ~agi F1 F2 {agi}{ag}
a3 quiet: F1 F2 ~x none
a3 throw: F1 F2 ~x {x}
a4 quiet: ~x F1 F2 none
a4 throw: ~x F1 F2 {x}
a5 quiet: ~x F1 F2 none
a5 throw: ~x F1 F2 {x}
a6 quiet: ~e F1 F2 none
a6 throw: ~e F1 F2 {e}
a7 quiet: ~it F1 F2 F3 F4 none
a7 throw: ~it F1 F2 F3 F4 {it}
a8 quiet: F1 F2 ~o none
a8 throw: F1 F2 ~o {o}
a9 quiet: F1 F2 ~o none
a9 throw: F1 F2 ~o {o}
a10 quiet: F1 F2 ~p ~o none
a10 throw: F1 F2 ~p ~o {o}
a11 quiet: F1 F2 ~x none
a11 throw: F1 F2 ~x {x}
a12 quiet: F1 F2 ~this none
a12 throw: F1 F2 ~this {this}
a13 quiet: F1 F2 ~this ~b none
a13 throw: F1 F2 ~this ~b {this}
a14 quiet: F1 F2 ~this none
a14 throw: F1 F2 ~this {this}
a15 quiet: F1 F2 F3 F4 ~this none
a15 throw: F1 F2 F3 F4 ~this {this}
a16 quiet: F1 F2 ~use none
a16 throw: F1 F2 ~use {use}
a17 quiet: ~in F1 F2 ~it F3 F4 none
a17 throw: ~in F1 F2 ~it F3 F4 {it}{in}
a18 quiet: F1 F2 ~it none
a18 throw: F1 F2 ~it {it}
a19 quiet: ~it F1 F2 none
a19 throw: ~it F1 F2 {it}
a20 quiet: F1 ~e F2 none
a20 throw: F1 ~e {e}
a21 quiet: F1 F2 ~use ~item none
a21 throw: F1 F2 ~use ~item {use}
a22 quiet: F1 F2 ~value ~key none
a22 throw: F1 F2 ~value ~key {key}
a23 quiet: ~x F1 F2 none
a23 throw: ~x F1 F2 {x}
a24 quiet: ~x ~inner F1 F2 none
a24 throw: ~x ~inner F1 F2 {x}
