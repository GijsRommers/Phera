--TEST--
The cycle collector calls destructors in the order of creation
--FILE--
<?php
// The destructors of a cycle run in the order the objects were made, whatever
// ids they got, and a property bound to a reference does not hide a cycle.
class N { public $a, $b, $l; function __construct(public $n) {} function __destruct() { echo "~{$this->n}"; } }
class P { public $a, $b, $l; }
function t($k, $f) { echo "$k: "; $f(); echo '|'; gc_collect_cycles(); echo "\n"; }
t(1, function () { $a = new N(1); $b = new N(2); $a->a = $b; $b->a = $a; });
t(2, function () { $a = new N(1); $b = new N(2); $c = new N(3); $a->a = $b; $b->a = $c; $c->a = $a; });
t(3, function () { $a = new N(1); $b = new N(2); $c = new N(3); $a->a = $c; $b->a = $a; $c->a = $b; });
t(4, function () { $a = new N(1); $a->a = $a; $a->b = new N(2); $a->l = [new N(3), new N(4)]; });
t(6, function () { $a = new N(1); $a->a = function () use ($a) {}; $a->b = new N(2); });
t(7, function () { $a = new N(1); $b = new N(2); $a->a = $a; $b->a = $b; });
t(8, function () { $a = new N(1); $b = new N(2); $a->a = $a; $b->a = $b; $b = null; $a = null; });
t(9, function () { $a = new N(1); $b = new N(2); $c = new N(3); $a->a = $b; $a->b = $c; $b->a = $a; $c->b = $a; $c->a = $b; });
t(11, function () { $a = new N(1); $b = new N(2); $x = [$a, $b]; $a->a = &$x; });
t(12, function () { $a = new N(1); $o = new P; $o->a = $a; $o->b = $o; $a->a = new N(2); $a->b = $o; });
t(13, function () { $a = new N(1); $x = $a; $a->a = &$x; });
t(14, function () { $a = new N(1); $x = [$a, 2]; $a->a = &$x; unset($x); });
t(15, function () { $a = new N(1); $a->a = [&$a]; });
t(16, function () { $a = new N(1); $a->a = $a; $x = &$a->a; });
t(17, function () { $a = new P; $x = [$a]; $a->a = &$x; echo gc_collect_cycles(); });
(function () { $a = new P; $x = [$a]; $a->a = &$x; })();
var_dump(gc_collect_cycles());
?>
--EXPECT--
1: |~1~2
2: |~1~2~3
3: |~1~2~3
4: |~1~2~3~4
6: |~1~2
7: |~1~2
8: |~1~2
9: |~1~2~3
11: |~1~2
12: |~1~2
13: |~1
14: |~1
15: |~1
16: |~1
17: 0|
int(2)
