--TEST--
?? ??= isset() and empty() of variables
--FILE--
<?php
// A variable as the operand of ??, ??=, isset() and empty(): set, null,
// without a value, behind a reference, and reached by name.
function kinds($set, $null, $which) {
    if ($which) { $maybe = 'given'; }
    $r = [$set ?? 'd', $null ?? 'd', $maybe ?? 'd', $never ?? 'd', $never ?? $maybe ?? $null ?? 'last'];
    $r[] = [isset($set), isset($null), isset($maybe), isset($never), isset($set, $maybe), isset($set, $null)];
    $r[] = [empty($set), empty($null), empty($maybe), empty($never), !empty($set), !isset($maybe)];
    return json_encode($r);
}
echo kinds(1, null, true), "\n", kinds('0', null, false), "\n", kinds([], null, false), "\n";

function conditions($a, $b) {
    $r = '';
    if (isset($a)) { $r .= 'a'; }
    if (!isset($a)) { $r .= 'A'; }
    if (isset($a, $b)) { $r .= 'ab'; }
    if (!isset($a, $b)) { $r .= 'AB'; }
    if (empty($a)) { $r .= 'e'; } else { $r .= 'E'; }
    if (!empty($a)) { $r .= 'n'; } else { $r .= 'N'; }
    if (empty($u)) { $r .= 'u'; }
    if (!empty($u) || isset($u)) { $r .= 'X'; }
    if ($a ?? $b) { $r .= 't'; } else { $r .= 'f'; }
    if ($u ?? false) { $r .= 'X'; }
    if (!($u ?? true)) { $r .= 'X'; }
    while (isset($w)) { $r .= 'X'; }
    for ($i = 0; empty($found); $i++) { if ($i === 3) { $found = $i; } }
    return $r . $i . ($a ? '+' : '-');
}
foreach ([1, 0, null, '', '0', 'x', [], [0], 1.5, -0.0, true, false, new stdClass] as $a) {
    echo conditions($a, null), ' ', conditions($a, 1), "\n";
}

echo "the warning comes from the read, not from the test\n";
function warns($which) {
    if ($which) { $x = 1; }
    $r = isset($x) ? 'set' : $x;
    var_dump($r, $x ?? null, empty($x) ? $x : 'full');
    if ($x === null) { echo "null\n"; }
    if (null !== $x) { echo "not null\n"; }
}
warns(true); warns(false);

echo "references\n";
function references(&$out, &$null) {
    $alias = &$out;
    $r = [$out ?? 'd', $alias ?? 'd', $null ?? 'd', isset($null), empty($alias)];
    $null ??= 'filled';
    $alias ??= 'no';
    return $r;
}
$o = 5; $n = null; echo json_encode(references($o, $n)), json_encode([$o, $n]), "\n";

echo "assignment\n";
function side($v) { echo "side($v) "; return $v; }
function assign($p, $q = null) {
    $r = [$p ??= side('p'), $q ??= side('q'), $u ??= side('u')];
    $u ??= side('again');
    $s = $u ??= 'no';
    $arr ??= []; $arr[] = 1; $arr ??= side('arr');
    return json_encode([$p, $q, $r, $u, $s, $arr]);
}
echo assign(1), "\n", assign(null, 2), "\n";

echo "statics, globals and captures\n";
function counted() { static $n; $n ??= 10; return isset($n) ? $n++ : 'no'; }
echo counted(), counted(), counted(), "\n";
$g = 'global'; function globals() { global $g, $nog; return ($g ?? 'd') . ($nog ?? 'd') . (isset($nog) ? 1 : 0); }
echo globals(), "\n";
$c = function ($k = null) use ($g) { return ($k ?? $g) . ($g ?? $k); }; echo $c(), $c('k'), "\n";
$f = fn ($k) => $k ?? $g ?? 'none'; echo $f(null), $f(1), "\n";

echo "by name\n";
function named(array $vars, $name) {
    extract($vars);
    $r = [$a ?? 'd', isset($a), empty($b), $b ?? 'd', isset($c)];
    $$name = 'dynamic';
    return json_encode([$r, $c ?? 'd', isset($c), get_defined_vars()['c'] ?? null]);
}
echo named(['a' => 1, 'b' => null], 'c'), named(['b' => 2], 'a'), "\n";
echo $undefined ?? 'top', isset($undefined) ? 1 : 0, empty($undefined) ? 1 : 0, isset($GLOBALS['g']) ? 1 : 0, $GLOBALS['zz'] ?? 'gd', $_GET ?? 'x' ?: 'empty', "\n";
eval('echo $undefined ?? "eval", isset($g) ? 1 : 0, empty($g) ? 1 : 0, "\n";');

echo "unset and objects\n";
class D { public function __construct(public $n) {} public function __destruct() { echo "~{$this->n} "; } }
function objects($o) {
    $x = $o ?? new D('never');
    unset($o);
    $y = $o ?? new D('second');
    $x = null; echo "after x ";
    $y = $y ?? null; $z = $z ?? $y; unset($y); echo isset($y) ? 'X' : "unset ";
    $z = isset($z) ? null : $z; echo "end\n";
}
objects(new D('first'));
class T { public $p; function m() { return [isset($this), empty($this), ($this ?? null) === $this]; } static function s() { return [isset($this), empty($this)]; } }
echo json_encode([(new T)->m(), T::s()]), "\n";

function generated($a) { yield $a ?? 'd'; $b = yield; yield $b ?? 'nothing'; yield isset($c); }
foreach (generated(null) as $v) { var_dump($v); }
$g2 = generated(1); $g2->next(); echo $g2->send('sent'), "\n";

echo "hot\n";
function hot($n, $m) { $hits = 0; $len = 0; $missing = null; $set = 'abc';
    for ($i = 0; $i < $n; $i++) {
        $len += strlen($missing ?? 'default'); $len += strlen($set ?? 'default');
        if (isset($set)) { $hits++; } if (isset($missing)) { $hits += 100; } if (empty($missing)) { $hits++; } if (!empty($set)) { $hits++; }
        if (isset($nope)) { $hits += 1000; } $hits += $nope ?? 1; $t = $m ?? $i; $last ??= $i; $hits += $t;
        if ($i === 5000) { $missing = 'now'; $nope = 3; } }
    return "$hits|$len|$last"; }
echo hot(10000, null), "\n", hot(10000, 2), "\n";
--EXPECTF--
[1,"d","given","d","given",[true,false,true,false,true,false],[false,true,false,true,true,false]]
["0","d","d","d","last",[true,false,false,false,false,false],[true,true,true,true,false,true]]
[[],"d","d","d","last",[true,false,false,false,false,false],[true,true,true,true,false,true]]
aABEnut4+ aabEnut4+
aABeNuf4- aabeNuf4-
AABeNuf4- AABeNut4-
aABeNuf4- aabeNuf4-
aABeNuf4- aabeNuf4-
aABEnut4+ aabEnut4+
aABeNuf4- aabeNuf4-
aABEnut4+ aabEnut4+
aABEnut4+ aabEnut4+
aABeNuf4- aabeNuf4-
aABEnut4+ aabEnut4+
aABeNuf4- aabeNuf4-
aABEnut4+ aabEnut4+
the warning comes from the read, not from the test
string(3) "set"
int(1)
string(4) "full"
not null

Warning: Undefined variable $x in %s on line 37

Warning: Undefined variable $x in %s on line 38
NULL
NULL
NULL

Warning: Undefined variable $x in %s on line 39
null

Warning: Undefined variable $x in %s on line 40
references
[5,5,"d",false,false][5,"filled"]
assignment
side(q) side(u) [1,"q",[1,"q","u"],"u","u",[1]]
side(p) side(u) ["p",2,["p",2,"u"],"u","u",[1]]
statics, globals and captures
101112
globald0
globalglobalkglobal
global1
by name
[[1,true,true,"d",false],"dynamic",true,"dynamic"][["d",false,false,2,false],"d",false,null]
top011gdempty
eval10
unset and objects
~first after x unset ~second end
[[true,false,true],[false,true]]
string(1) "d"
NULL
string(7) "nothing"
bool(false)
sent
hot
55538899|80004|0
5563899|80004|0
