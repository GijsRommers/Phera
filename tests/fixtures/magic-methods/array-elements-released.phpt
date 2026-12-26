--TEST--
What such methods replace is destroyed inside them, and at the same time as in PHP
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D { function __construct(public $n) {} function __destruct() { echo "~$this->n("; foreach (debug_backtrace() as $t) echo $t['function'], ':', $t['line'] ?? '-', ' '; echo ")\n"; } }
class S implements ArrayAccess { protected $d = []; function __set($k, $v) { $this->d[$k] = $v; } function __get($k) { return $this->d[$k] ?? null; } function __isset($k) { return isset($this->d[$k]); } function __unset($k) { unset($this->d[$k]); }
 function offsetExists(mixed $o): bool { return isset($this->d[$o]); } function offsetGet(mixed $o): mixed { return $this->d[$o]; } function offsetSet(mixed $o, mixed $v): void { $this->d[$o] = $v; } function offsetUnset(mixed $o): void { unset($this->d[$o]); } function all() { return $this->d; } }
$s = new S; $s->a = new D('a1'); $s->a = new D('a2'); $s->a = 1; echo "--\n";
$s['b'] = new D('b1'); $s['b'] = new D('b2'); $s['b'] = [new D('b3')]; $s['b'] = 2; echo "--\n";
$x = new D('x'); $s->x = $x; $x = null; echo "still\n"; $x = $s->x; $s->x = 1; echo "held\n"; $x = $s->x; echo "gone\n";
$s->k = new D('k'); $y = $s->k; $y = $s->nope; echo "k held\n"; $all = $s->all(); $s->k = 5; echo "in all\n"; $all = null; echo "now\n";
$z = new D('z'); $z = $s->a; echo "z gone\n"; $z = new D('z2'); $z = $s['a']; echo "z2 gone\n"; $z = new D('z3'); $z = $s['a'] ?? 1; echo "z3 gone\n"; $z = new D('z4'); $z = isset($s['a']); echo "\n"; $z = new D('z5'); $z = isset($s->a); $z = new D('z6'); $z = $s->a ?? 2; echo "ok\n";
$s->last = new D('last'); unset($s->last); echo "unset\n"; $s->end = new D('end'); $s['end2'] = new D('end2');
function f() { $s = new S; $s->in = new D('in'); $s->in = new D('in2'); return $s->in; } $q = f(); echo "q\n"; f(); echo "end\n";
--EXPECT--
~a1(__destruct:4 __set:6 )
~a2(__destruct:4 __set:6 )
--
~b1(__destruct:5 offsetSet:7 )
~b2(__destruct:5 offsetSet:7 )
~b3(__destruct:5 offsetSet:7 )
--
still
held
~x(__destruct:8 )
gone
k held
in all
~k(__destruct:9 )
now
~z(__destruct:10 )
z gone
~z2(__destruct:10 )
z2 gone
~z3(__destruct:10 )
z3 gone
~z4(__destruct:10 )

~z5(__destruct:10 )
~z6(__destruct:10 )
ok
~last(__destruct:4 __unset:11 )
unset
~in(__destruct:4 __set:12 f:12 )
q
~in(__destruct:4 __set:12 f:12 )
~in2(__destruct:12 )
end
~in2(__destruct:- )
~end(__destruct:- )
~end2(__destruct:- )
