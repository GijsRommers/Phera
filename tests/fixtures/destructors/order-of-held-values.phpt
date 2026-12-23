--TEST--
Held values are released in order, each before the next
--FILE--
<?php
class N { public $a, $b, $l; function __construct(public $n) {} function __destruct() { echo "~{$this->n}"; } }
function n($n, $a = null, $b = null, $l = null) { $o = new N($n); $o->a = $a; $o->b = $b; $o->l = $l; return $o; }
class P { public $a, $b, $l; function __construct($a = null, $b = null, $l = null) { $this->a = $a; $this->b = $b; $this->l = $l; } }
// Values go in the order they are held, and what an object holds goes before
// the value after it, also when the destructor of an earlier one is what
// releases them.
$t = [
    'properties' => fn() => n(1, n(2), n(3), [n(4), n(5)]),
    'plain holder' => fn() => [new P(n(1)), n(2), new P(n(3))],
    'nested lists' => fn() => [n(1), [n(2), [n(3)], n(4)], n(5)],
    'shared' => fn() => [$x = n(1), n(2, $x), n(3, $x)],
    'shared deeper' => fn() => n(1, null, null, ['a' => $x = n(2), 'k' => n(3), [$x]]),
    'closure' => fn() => (function () { $c = n(1); $d = n(2); return function () use ($c, $d) { return $c; }; })(),
    'closure in list' => fn() => [(function () { $c = n(1); return fn() => $c; })(), n(2)],
    'queue' => fn() => (function () { $s = new SplQueue; $s[] = n(1); $s[] = n(2, n(3)); return $s; })(),
    'reference' => fn() => (function () { $a = [n(1), n(2)]; $b = &$a[0]; return [$a, n(3)]; })(),
    'generator' => fn() => (function () { $g = (function () { $l = n(1); $m = n(2); try { yield 1; } finally { echo 'F'; } })(); $g->current(); return [$g, n(3)]; })(),
];
foreach ($t as $name => $f) {
    echo "$name: ";
    $v = $f(); $v = null; echo ' | ';
    (function ($v) { echo '-'; })($f()); echo ' | ';
    $q = ['z' => $f(), 'y' => n(9)]; $q = []; echo ' | ';
    $f(); echo ' | ';
    (function () use ($f) { $a = $f(); $b = n(7); echo '='; })(); echo ' | ';
    try { (function () use ($f) { $a = $f(); $b = n(7); throw new Exception; })(); } catch (Exception $e) { $e = null; echo '!'; }
    echo "\n";
}
echo "ids: ";
(function () { $p = new P(new P(new P), new P, [new P]); $p = null; })();
for ($i = 0, $r = []; $i < 6; $i++) { $r[] = $o = new P; echo spl_object_id($o), ' '; }
echo "\n";
?>
--EXPECT--
properties: ~1~2~3~4~5 | -~1~2~3~4~5 | ~1~2~3~4~5~9 | ~1~2~3~4~5 | =~1~2~3~4~5~7 | ~1~2~3~4~5~7!
plain holder: ~1~2~3 | -~1~2~3 | ~1~2~3~9 | ~1~2~3 | =~1~2~3~7 | ~1~2~3~7!
nested lists: ~1~2~3~4~5 | -~1~2~3~4~5 | ~1~2~3~4~5~9 | ~1~2~3~4~5 | =~1~2~3~4~5~7 | ~1~2~3~4~5~7!
shared: ~2~3~1 | -~2~3~1 | ~2~3~1~9 | ~2~3~1 | =~2~3~1~7 | ~2~3~1~7!
shared deeper: ~1~3~2 | -~1~3~2 | ~1~3~2~9 | ~1~3~2 | =~1~3~2~7 | ~1~3~2~7!
closure: ~1~2 | -~1~2 | ~1~2~9 | ~1~2 | =~1~2~7 | ~1~2~7!
closure in list: ~1~2 | -~1~2 | ~1~2~9 | ~1~2 | =~1~2~7 | ~1~2~7!
queue: ~2~3~1 | -~2~3~1 | ~2~3~1~9 | ~2~3~1 | =~2~3~1~7 | ~2~3~1~7!
reference: ~1~2~3 | -~1~2~3 | ~1~2~3~9 | ~1~2~3 | =~1~2~3~7 | ~1~2~3~7!
generator: F~1~2~3 | -F~1~2~3 | F~1~2~3~9 | F~1~2~3 | =F~1~2~3~7 | F~1~2~3~7!
ids: 15 11 12 13 16 17 
