--TEST--
Methods at every distance from each other keep their own literals, properties and scope
--FILE--
<?php
// The literals, property sites and class scope of a function come from a
// small table by its number. Chains of methods at every distance from each
// other must each keep their own. The bodies hold only what stays in the
// tier with that table: no string operators, and arguments from variables.
$code = '';
for ($step = 1; $step < 9; $step++) {
    $code .= "class Step$step {\n";
    for ($m = 0; $m < 9; $m++) {
        $code .= "  private \$own$m = " . ($step * 10 + $m) . ";\n";
    }
    $code .= "  public \$runs = 0; public \$tag = '';\n";
    for ($m = 0; $m < 9; $m++) {
        $to = ($m + $step) % 9;
        $code .= "  function m$m(\$depth) {\n"
            . "    \$this->runs++;\n"
            . "    \$below = 1;\n"
            . "    if (\$depth > 0) { \$next = \$depth - 1; \$below = \$this->m$to(\$next); }\n"
            . "    \$own = \$this->own$m;\n"
            . "    \$this->own$m = \$own + 1;\n"
            . "    \$this->tag = 'step $step, method $m';\n"
            . "    \$sum = \$below * 3;\n"
            . "    \$sum = \$sum + \$own;\n"
            . "    return \$sum;\n  }\n";
    }
    $code .= "  function run(\$times) {\n    \$last = 0;\n"
        . "    for (\$i = 0; \$i < \$times; \$i++) { \$last = \$this->m0(7); }\n    return \$last;\n  }\n}\n";
}
eval($code);
for ($step = 1; $step < 9; $step++) {
    $class = "Step$step";
    $object = new $class;
    echo $object->run(300), ' ', $object->runs, ' ', $object->tag, "\n";
}

// One closure in the scope of a class and of its parent, which each have a
// private property of the same name, called from methods at four distances.
class Above
{
    private $own = 10;
    public $calls = 0;
}
class Below extends Above
{
    private $own = 2000;
}
class Callers
{
    function a($one, $two, $times)
    {
        $sum = 0;
        for ($i = 0; $i < $times; $i++) {
            $x = $one($i);
            $sum = $sum + $x;
            $x = $two($i);
            $sum = $sum + $x;
        }
        return $sum;
    }
    function b($one, $two, $times)
    {
        $sum = 1;
        for ($i = 0; $i < $times; $i++) {
            $x = $one($i);
            $sum = $sum + $x;
            $x = $two($i);
            $sum = $sum + $x;
        }
        return $sum;
    }
    function c($one, $two, $times)
    {
        $sum = 2;
        for ($i = 0; $i < $times; $i++) {
            $x = $one($i);
            $sum = $sum + $x;
            $x = $two($i);
            $sum = $sum + $x;
        }
        return $sum;
    }
    function d($one, $two, $times)
    {
        $sum = 3;
        for ($i = 0; $i < $times; $i++) {
            $x = $one($i);
            $sum = $sum + $x;
            $x = $two($i);
            $sum = $sum + $x;
        }
        return $sum;
    }
}
$object = new Below;
$read = function ($add) {
    $this->calls++;
    $own = $this->own;
    $this->own = $own + 1;
    return $own + $add;
};
$above = Closure::bind($read, $object, Above::class);
$below = Closure::bind($read, $object, Below::class);
$callers = new Callers;
echo $callers->a($above, $below, 300), "\n";
echo $callers->b($below, $above, 300), "\n";
echo $callers->c($above, $below, 300), "\n";
echo $callers->d($below, $above, 300), "\n";
echo $above(0), ' ', $below(0), ' ', $object->calls, "\n";

// An exception leaves a callee that shares its caller's place, and the
// caller goes on with its own properties.
class Fails
{
    public $total = 0;
    private $limit = 250;
    function run($times)
    {
        for ($i = 0; $i < $times; $i++) {
            $x = $this->late($i);
            $this->total = $this->total + $x;
        }
    }
    function p1() { return 1; }
    function p2() { return 2; }
    function p3() { return 3; }
    function late($i)
    {
        $this->total++;
        $limit = $this->limit;
        if ($i === $limit) {
            throw new RuntimeException('too late');
        }
        return 2;
    }
}
$fails = new Fails;
foreach ([200, 300, 100] as $times) {
    try {
        $fails->run($times);
        echo 'done ';
    } catch (RuntimeException $e) {
        $trace = $e->getTrace();
        echo $e->getMessage(), ' in ', $trace[0]['function'], ' of ', $trace[1]['function'], ' ';
    }
    echo $fails->total, "\n";
}
?>
--EXPECT--
1041405 2400 step 1, method 0
1067098 2400 step 2, method 0
2980223 2400 step 3, method 0
1126260 2400 step 4, method 0
1173013 2400 step 5, method 0
3084680 2400 step 6, method 0
1232175 2400 step 7, method 0
1257868 2400 step 8, method 0
782400
962401
1142402
1322403
1210 3200 2402
done 600
too late in late of run 1351
done 1651
