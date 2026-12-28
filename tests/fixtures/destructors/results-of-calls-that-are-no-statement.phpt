--TEST--
results-of-calls-that-are-no-statement
--FILE--
<?php
class D { function __construct(public string $n) {} function __destruct() { echo "  ~{$this->n} from ", debug_backtrace()[1]['function'] ?? 'main', "\n"; }
  static function s() { $l = new D('local'); return new D('result'); } function m() { $l = new D('local'); return new D('result'); } function __invoke() { $l = new D('local'); return new D('result'); } function __call($n, $a) { $l = new D('local'); return new D('result'); } }
function f($a = 1) { $l = new D('local'); return new D('result'); }
function g() { $l = new D('local'); try { return new D('result'); } finally {} }
function id($x) { return $x; }
$d = new D('guard'); $n = 'f'; $i = 0; $t = 1; $a = [1]; $null = null; $c = f(...);
foreach (['f', 'g'] as $n) {
echo "statement $n\n"; $n(); f(); g();
echo "silenced\n"; @f(); @g(); @$n();
echo "void\n"; (void) f(); (void) g(); (void) $n();
echo "void silenced\n"; (void) @f(); (void) @g(); @f();
echo "match\n"; match (true) { default => f() }; match (true) { default => g() };
echo "ternary\n"; $i ? f() : g(); $t ? f() : g(); $i ?: f(); $t ?: f(); $i ?: g();
echo "coalesce\n"; $null ?? f(); $null ?? g(); f() ?? 1;
echo "logic\n"; $t && f(); $i || g(); $t and f(); $t xor f(); !f();
echo "parentheses\n"; (f()); (g()); ((f()));
echo "methods\n"; $d->m(); (void) $d->m(); $d?->m(); (void) $d?->m(); @$d->m(); @$d?->m(); $t ? $d->m() : 0;
echo "static\n"; D::s(); (void) D::s(); @D::s(); $t ? D::s() : 0; match (1) { 1 => D::s() };
echo "invoke\n"; $d(); (void) $d(); $c(); (void) $c(); (f(...))(); [$d, 'm'](); (void) [$d, 'm']();
echo "unpacked\n"; f(...$a); (void) f(...$a); f(a: 1); (void) f(a: 1);
echo "magic\n"; $d->none(); (void) $d->none(); @$d->none();
echo "new\n"; new D('new'); (void) new D('new'); $t ? new D('new') : 0; @new D('new');
echo "pipe\n"; 1 |> f(...); 1 |> $c; (void) (1 |> f(...));
echo "for\n"; for (f(), g(); $i < 1; $i++, f(), g()) {} $i = 0; for ($i = 0; $i < 2; $i++) { $i % 2 ? f() : g(); } $i = 0;
echo "chain\n"; id(f()); (void) id(f()); id(id(f())); f()->m(); (void) f()->m(); $t ? f()->m() : 0;
echo "assigned\n"; $x = f(); unset($x); $x = $t ? f() : 0; $x = null; [f(), g()];
}
function rec($n) { return $n ? rec($n - 1) : f(); }
echo "recursion\n"; rec(2); echo "again\n"; rec(2); echo "used\n"; $x = rec(1); $x = null; (void) rec(1);
echo "end\n";
--EXPECT--
statement f
  ~result from f
  ~local from main
  ~result from f
  ~local from main
  ~result from g
  ~local from main
silenced
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from f
  ~local from main
void
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
void silenced
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
match
  ~local from main
  ~result from main
  ~local from main
  ~result from main
ternary
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
coalesce
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
logic
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
parentheses
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from f
  ~local from main
methods
  ~result from m
  ~local from main
  ~local from main
  ~result from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
  ~result from m
  ~local from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
static
  ~result from s
  ~local from main
  ~local from main
  ~result from main
  ~result from s
  ~local from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
invoke
  ~result from __invoke
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
unpacked
  ~result from f
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
magic
  ~result from __call
  ~local from main
  ~local from main
  ~result from main
  ~result from __call
  ~local from main
new
  ~new from main
  ~new from main
  ~new from main
  ~new from main
pipe
  ~result from f
  ~local from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
for
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
chain
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from m
  ~local from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
assigned
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
statement g
  ~result from g
  ~local from main
  ~result from f
  ~local from main
  ~result from g
  ~local from main
silenced
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from g
  ~local from main
void
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
void silenced
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
match
  ~local from main
  ~result from main
  ~local from main
  ~result from main
ternary
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
coalesce
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
logic
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
parentheses
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from f
  ~local from main
methods
  ~result from m
  ~local from main
  ~local from main
  ~result from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
  ~result from m
  ~local from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
static
  ~result from s
  ~local from main
  ~local from main
  ~result from main
  ~result from s
  ~local from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
invoke
  ~result from __invoke
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~result from m
  ~local from main
  ~local from main
  ~result from main
unpacked
  ~result from f
  ~local from main
  ~local from main
  ~result from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
magic
  ~result from __call
  ~local from main
  ~local from main
  ~result from main
  ~result from __call
  ~local from main
new
  ~new from main
  ~new from main
  ~new from main
  ~new from main
pipe
  ~result from f
  ~local from main
  ~result from f
  ~local from main
  ~local from main
  ~result from main
for
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~result from f
  ~local from main
  ~result from g
  ~local from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
chain
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~result from m
  ~local from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
assigned
  ~local from main
  ~result from main
  ~local from main
  ~result from main
  ~local from main
  ~local from main
  ~result from main
  ~result from main
recursion
  ~local from rec
  ~result from rec
again
  ~local from rec
  ~result from rec
used
  ~local from rec
  ~result from main
  ~local from rec
  ~result from main
end
  ~guard from main
