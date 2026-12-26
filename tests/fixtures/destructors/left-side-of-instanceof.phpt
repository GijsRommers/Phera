--TEST--
The left side of instanceof goes at once
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if ($GLOBALS['throw'] && --$GLOBALS['throw'] === 0) throw new Exception("E:$m"); return true; });
class D { public $id; static $c = 0; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class G {} class O { public $p = 1; public $o; }
function f2($x, $y) { echo 'f '; } function mk() { return new D; }
$tests = [
 'inst' => function () { if (mk() instanceof G) { echo 'yes '; } else { echo 'no '; } echo 'end '; },
 'inst2' => function () { if (mk() instanceof G) { echo 'yes '; } echo 'end '; },
 'inst3' => function () { $a = 1; if ($a && mk() instanceof G) { echo 'yes '; } echo 'end '; },
 'inst4' => function () { if ((mk() ?? 1) instanceof G) { echo 'yes '; } echo 'end '; },
 'inst5' => function () { if (($a ?? mk()) instanceof G) { echo 'yes '; } echo 'end '; },
 'inst6' => function () { if (!((1 ? mk() : 2) instanceof G)) { echo 'no '; } echo 'end '; },
 'inst7' => function () { while (mk() instanceof G) { } echo 'end '; },
 'inst8' => function () { if ((mk()) instanceof G || [mk()] instanceof G) { } echo 'end '; },
 'inst9' => function () { $c = 'G'; if (mk() instanceof $c) { } echo 'end '; },
 'inst10' => function () { if ((clone mk()) instanceof G) { } echo 'end '; },
 'inst11' => function () { if ((mk() ?: 1) instanceof G) { } echo 'end '; },
 'inst12' => function () { if ((@mk()) instanceof G) { } echo 'end '; },
 'inst13' => function () { if ((match (1) { 1 => mk() }) instanceof G) { } echo 'end '; },
 'inst14' => function () { if ((1 |> (fn($x) => mk())) instanceof G) { } echo 'end '; },
 'inst15' => function () { if (((array) mk()) instanceof G) { } echo 'end '; },
 'inst16' => function () { if (f2(mk(), 1) || mk() instanceof G) { } echo 'end '; },
];
foreach ($tests as $name => $test) foreach ([0, 1, 2, 3] as $limit) { $GLOBALS["throw"] = $limit;
    D::$c = 0; echo "$name/$limit: ";
    try { $r = $test(); $GLOBALS['throw'] = 0; echo '= ', json_encode($r); } catch (Throwable $e) { $GLOBALS['throw'] = 0; for (; $e; $e = $e->getPrevious()) echo ' ! ', get_class($e), ' ', $e->getMessage(); }
    echo "\n";
}
--EXPECT--
inst/0: ~1 no end = null
inst/1: ~1 no end = null
inst/2: ~1 no end = null
inst/3: ~1 no end = null
inst2/0: ~1 end = null
inst2/1: ~1 end = null
inst2/2: ~1 end = null
inst2/3: ~1 end = null
inst3/0: ~1 end = null
inst3/1: ~1 end = null
inst3/2: ~1 end = null
inst3/3: ~1 end = null
inst4/0: ~1 end = null
inst4/1: ~1 end = null
inst4/2: ~1 end = null
inst4/3: ~1 end = null
inst5/0: ~1 end = null
inst5/1: ~1 end = null
inst5/2: ~1 end = null
inst5/3: ~1 end = null
inst6/0: ~1 no end = null
inst6/1: ~1 no end = null
inst6/2: ~1 no end = null
inst6/3: ~1 no end = null
inst7/0: ~1 end = null
inst7/1: ~1 end = null
inst7/2: ~1 end = null
inst7/3: ~1 end = null
inst8/0: ~1 ~2 end = null
inst8/1: ~1 ~2 end = null
inst8/2: ~1 ~2 end = null
inst8/3: ~1 ~2 end = null
inst9/0: ~1 end = null
inst9/1: ~1 end = null
inst9/2: ~1 end = null
inst9/3: ~1 end = null
inst10/0: ~1 ~1 end = null
inst10/1: ~1 ~1 end = null
inst10/2: ~1 ~1 end = null
inst10/3: ~1 ~1 end = null
inst11/0: ~1 end = null
inst11/1: ~1 end = null
inst11/2: ~1 end = null
inst11/3: ~1 end = null
inst12/0: ~1 end = null
inst12/1: ~1 end = null
inst12/2: ~1 end = null
inst12/3: ~1 end = null
inst13/0: ~1 end = null
inst13/1: ~1 end = null
inst13/2: ~1 end = null
inst13/3: ~1 end = null
inst14/0: ~1 end = null
inst14/1: ~1 end = null
inst14/2: ~1 end = null
inst14/3: ~1 end = null
inst15/0: ~1 end = null
inst15/1: ~1 end = null
inst15/2: ~1 end = null
inst15/3: ~1 end = null
inst16/0: f ~1 ~2 end = null
inst16/1: f ~1 ~2 end = null
inst16/2: f ~1 ~2 end = null
inst16/3: f ~1 ~2 end = null
