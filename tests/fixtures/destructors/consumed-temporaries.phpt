--TEST--
Arguments and array elements are owned by the call and the array alone
--FILE--
<?php
// An argument belongs to the call and an element to its array: the caller keeps
// no copy, so a parameter set to null frees it, and a list frees in its order.
class N { public $a; function __construct(public $n) {} function __destruct() { echo "~{$this->n}"; } }
class P { public $a, $b; function __construct($a = null, $b = null) { $this->a = $a; $this->b = $b; } static function s($a, $b = null) { return [$a, $b]; } function m(...$a) { return $this; } }
function n($n, $a = null) { $o = new N($n); $o->a = $a; return $o; }
function id($x) { return $x; }
function v($x) { echo '.'; }
function w($x) { $x = null; echo '.'; }
$T = [
'arg' => function () { v([n(1, new P), n(3)]); echo '|'; },
'argnull' => function () { w([n(1, new P), n(3)]); echo '|'; },
'argnull2' => function () { w([n(1, new P), [n(2, new P), n(3)]]); echo '|'; },
'newarg' => function () { new P(n(1, new P), n(3)); echo '|'; },
'nested' => function () { w(new P(n(1, new P), n(3))); echo '|'; },
'static' => function () { P::s(n(1, new P), n(3)); echo '|'; },
'meth' => function () { (new P)->m(n(1, new P), n(3)); echo '|'; },
'chain' => function () { (new P(n(1, new P)))->m(n(2, new P), n(3))->m(n(4)); echo '|'; },
'assign' => function () { $x = [n(1, new P), n(3)]; $x = 1; echo '|'; },
'assign2' => function () { $x = [n(1, new P), n(3)]; unset($x[0]); echo '|'; },
'idx' => function () { [n(1, new P), n(3)][1]; echo '|'; },
'idx2' => function () { v([n(1, new P), n(3)][1]); echo '|'; },
'count' => function () { echo count([n(1, new P), n(3)]); echo '|'; },
'foreach' => function () { foreach ([n(1, new P), n(3)] as $v) { echo '.'; } echo '|'; unset($v); echo '+'; },
'foreach2' => function () { foreach ([n(1, new P), n(3)] as $k => $v) { echo '.'; break; } echo '|'; },
'if' => function () { if ([n(1, new P), n(3)]) echo '|'; },
'tern' => function () { $q = [n(1, new P), n(3)] ? 1 : 2; echo '|'; },
'cast' => function () { $q = (object)['a' => n(1, new P), 'b' => n(3)]; $q = null; echo '|'; },
'ret' => fn() => [n(1, new P), n(3)][0],
'throw' => function () { try { id([n(1, new P), n(3), throw new Exception]); } catch (Exception $e) { echo 'c'; } echo '|'; },
'throw2' => function () { try { id([n(1, new P), n(3), id(...[])]); } catch (Error $e) { echo 'c'; } echo '|'; },
'cufa' => function () { call_user_func('w', [n(1, new P), n(3)]); echo '|'; },
'concat' => function () { echo 'a' . count([n(1, new P), n(3)]) . count([n(5, new P), n(6)]); echo '|'; },
'prop' => function () { $o = new P; $o->a = [n(1, new P), n(3)]; $o->a = null; echo '|'; },
'gen' => function () { foreach ((function () { yield [n(1, new P), n(3)]; echo 'g'; yield 2; })() as $v) { echo '.'; } echo '|'; },
'match' => function () { w(match(true) { default => [n(1, new P), n(3)] }); echo '|'; },
'coal' => function () { w([n(1, new P), n(3)] ?? 1); echo '|'; },
'isset' => function () { var_dump(isset([n(1, new P), n(3)][5])); echo '|'; },
'spread' => function () { w([...[n(1, new P), n(3)], n(4, new P)]); echo '|'; },
'keys' => function () { w(['a' => n(1, new P), id('b') => n(3), 'c' => [n(5, new P)]]); echo '|'; },
'closure' => function () { $a = n(1, new P); (fn() => $a)(); echo '|'; $a = null; echo '+'; },
'closure2' => function () { (function () { return [n(1, new P), function () {}, n(3)]; })(); echo '|'; },
'cond' => function ($a = 1) { return $a ? [n(1, new P), n(3)] : null; },
'tryret' => function () { try { return [n(1, new P), n(3)]; } finally { echo 'F'; } },
];
foreach ($T as $k => $f) { echo "$k: "; $f(); echo " / "; $r = $f(); echo '='; $r = null; echo "\n"; }
class M { public $a; function __construct(public $n) {} function __destruct() { echo "~{$this->n}"; } function m($x, $y = 0) { $x = null; echo ','; } static function s($x, $y = 0) { $x = null; echo ','; } }
class C { function __construct($x, $y = 0) { $x = null; echo ','; } function __get($n) { return new M(8); } }
function u($x, $y = 0) { $x = null; echo '.'; }
function m($n) { return new M($n); }
$T = [
fn() => u(new M(1), new M(2)), fn() => u(m(1), m(2)), fn() => u(m(1), 2), fn() => u(m(1), strtoupper('a')), fn() => u(new M(1), $undef ?? 3),
fn() => u([new M(1)], m(2)), fn() => (new M(0))->m(m(1), m(2)), fn() => M::s(m(1), m(2)), fn() => new C(m(1), m(2)), fn() => u(y: m(2), x: m(1)), fn() => u(...[m(1), m(2)]), fn() => u(...[m(1)], y: m(2)),
function () { $f = 'u'; $f(m(1), m(2)); }, function () { $f = u(...); $f(m(1), m(2)); }, function () { $o = new C(1); echo '/'; u($o->x, $o->y); }, function () { $a = null; u($a ?? m(1), m(2)); u($a ? 1 : m(1), m(2)); u(true ? m(1) : 1, m(2)); u(match(1) { 1 => m(1) }, m(2)); u($a = m(1), m(2)); echo '|'; },
function () { $a = []; u($a['k'] = m(1), m(2)); $a = null; echo '|'; u((object)['a' => m(1)], m(2)); u((fn() => m(1))(), m(2)); u(clone m(1), m(2)); },
function () { array_push($GLOBALS['q'], m(1), m(2)); $GLOBALS['q'] = []; echo '|'; u(m(1)->a, m(2)); u([m(1)][0], m(2)); u([m(1), m(3)][1], m(2)); },
function () { $x = m(5)->n === 5 && m(6)->n; echo '|'; return m(1)->n; },
function () { u(new class(m(1)) { function __construct(public $v) {} }, m(2)); u(function () { static $v; }, m(2)); $k = m(4); u(fn() => $k, m(2)); $k = 1; echo '|'; },
];
$q = [];
foreach ($T as $k => $f) { echo "$k: "; $f(); echo "\n"; }
?>
--EXPECT--
arg: .~1~3| / .~1~3|=
argnull: ~1~3.| / ~1~3.|=
argnull2: ~1~2~3.| / ~1~2~3.|=
newarg: ~1~3| / ~1~3|=
nested: ~1~3.| / ~1~3.|=
static: ~1~3| / ~1~3|=
meth: ~1~3| / ~1~3|=
chain: ~2~3~4~1| / ~2~3~4~1|=
assign: ~1~3| / ~1~3|=
assign2: ~1|~3 / ~1|~3=
idx: ~1~3| / ~1~3|=
idx2: ~1.~3| / ~1.~3|=
count: ~1~32| / ~1~32|=
foreach: ..~1|~3+ / ..~1|~3+=
foreach2: .~3|~1 / .~3|~1=
if: ~1~3| / ~1~3|=
tern: ~1~3| / ~1~3|=
cast: ~1~3| / ~1~3|=
ret: ~3~1 / ~3=~1
throw: ~1~3c| / ~1~3c|=
throw2: ~1~3c| / ~1~3c|=
cufa: ~1~3.| / ~1~3.|=
concat: ~1~3~5~6a22| / ~1~3~5~6a22|=
prop: ~1~3| / ~1~3|=
gen: .g~1~3.| / .g~1~3.|=
match: ~1~3.| / ~1~3.|=
coal: ~1~3.| / ~1~3.|=
isset: ~1~3bool(false)
| / ~1~3bool(false)
|=
spread: ~1~3~4.| / ~1~3~4.|=
keys: ~1~3~5.| / ~1~3~5.|=
closure: |~1+ / |~1+=
closure2: ~1~3| / ~1~3|=
cond: ~1~3 / =~1~3
tryret: F~1~3 / F=~1~3
0: ~1.~2
1: ~1.~2
2: ~1.
3: ~1.
4: ~1.
5: ~1.~2
6: ~1,~2~0
7: ~1,~2
8: ~1,~2
9: ~1.~2
10: ~1.~2
11: ~1.~2
12: ~1.~2
13: ~1.~2
14: ,/~8.~8
15: ~1.~2~1.~2~1.~2~1.~2.~2|~1
16: .~2~1|~1.~2~1.~2~1~1.~2
17: ~1~2|~1.~2~1.~2~1~3.~2
18: ~5~6|~1
19: ~1.~2.~2.~2~4|
