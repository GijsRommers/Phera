--TEST--
Methods at every distance from each other keep their own literals, properties and scope
--FILE--
<?php
// A function's constants, property sites and class scope come from a small
// table by its number. Chains of methods at every distance from each other
// must each keep their own.
$code = '';
foreach (['A', 'B', 'C'] as $class) {
    $code .= "class $class {\n  private \$own = '$class'; public \$seen = 0; public \$next;\n";
    for ($m = 0; $m < 9; $m++) {
        $code .= "  function m$m(int \$depth, int \$step) {\n"
            . "    \$mark = '$class$m';\n    \$this->seen += $m;\n"
            . "    \$below = \$depth > 0 ? \$this->go(\$depth - 1, \$step, $m) : '';\n"
            . "    \$this->seen++;\n    return \$this->own . \$mark . '$class$m' . \$below;\n  }\n";
    }
    $code .= "  function go(int \$depth, int \$step, int \$m) {\n    \$to = (\$m + \$step) % 9;\n    \$other = \$this->next;\n";
    for ($m = 0; $m < 9; $m++) {
        $code .= "    if (\$to === $m) return \$other->m$m(\$depth, \$step);\n";
    }
    $code .= "  }\n}\n";
}
eval($code);

[$a, $b, $c] = [new A, new B, new C];
[$a->next, $b->next, $c->next] = [$b, $c, $a];

function chains(A $a, int $step): string
{
    $last = '';
    for ($i = 0; $i < 300; $i++) {
        $last = $a->m0(7, $step);
    }
    return $last;
}

for ($step = 0; $step < 9; $step++) {
    echo $step, ' ', chains($a, $step), "\n";
}
echo $a->seen, ' ', $b->seen, ' ', $c->seen, "\n";

// The same closure in one class scope and then in another, between methods
// that share its place.
class P { private $v = 'p'; public $n = 0; }
class Q { private $v = 'q'; public $n = 0; }
$read = function (int $by) { $this->n += $by; return $this->v; };
$in = [Closure::bind($read, new P, P::class), Closure::bind($read, new Q, Q::class)];

function both(array $in, A $a): string
{
    $out = '';
    for ($i = 0; $i < 400; $i++) {
        $f = $in[$i % 2];
        $out = substr($out . $f(1) . $a->m0(0, 0), -12);
    }
    return $out;
}
echo both($in, $a), "\n";

// An exception leaves a callee that shares its caller's place, and the caller goes on
// with its own properties.
class W
{
    public $list = [1, 2, 3];
    public $total = 0;
    function outer(int $n)
    {
        for ($i = 0; $i < $n; $i++) {
            $this->total += $this->inner($i % 3);
        }
        return $this->total;
    }
    function p1() { return 1; }
    function p2() { return 2; }
    function p3() { return 3; }
    function inner(int $k)
    {
        $list = $this->list;
        return $list[$k] ?? 0;
    }
    function fails(int $n)
    {
        for ($i = 0; $i < $n; $i++) {
            $this->total += $this->late($i);
        }
    }
    function p4() { return 4; }
    function p5() { return 5; }
    function p6() { return 6; }
    function late(int $i)
    {
        $this->total++;
        if ($i === 250) {
            throw new RuntimeException("at $i, total {$this->total}");
        }
        return 1;
    }
}
$w = new W;
echo $w->outer(300), "\n";
try {
    $w->fails(300);
} catch (RuntimeException $e) {
    echo $e->getMessage(), ' in ', $e->getTrace()[0]['function'], ' of ', $e->getTrace()[1]['function'], "\n";
}
echo $w->total, "\n";
?>
--EXPECT--
0 AA0A0BB0B0CC0C0AA0A0BB0B0CC0C0AA0A0BB0B0
1 AA0A0BB1B1CC2C2AA3A3BB4B4CC5C5AA6A6BB7B7
2 AA0A0BB2B2CC4C4AA6A6BB8B8CC1C1AA3A3BB5B5
3 AA0A0BB3B3CC6C6AA0A0BB3B3CC6C6AA0A0BB3B3
4 AA0A0BB4B4CC8C8AA3A3BB7B7CC2C2AA6A6BB1B1
5 AA0A0BB5B5CC1C1AA6A6BB2B2CC7C7AA3A3BB8B8
6 AA0A0BB6B6CC3C3AA0A0BB6B6CC3C3AA0A0BB6B6
7 AA0A0BB7B7CC5C5AA3A3BB1B1CC8C8AA6A6BB4B4
8 AA0A0BB8B8CC7C7AA6A6BB5B5CC4C4AA3A3BB2B2
24300 40500 27000
pAA0A0qAA0A0
600
at 250, total 1101 in late of fails
1101
