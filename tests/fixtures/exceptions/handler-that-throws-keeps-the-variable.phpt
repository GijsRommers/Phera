--TEST--
A variable keeps its value when the error handler throws
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if ($GLOBALS['throw'] && --$GLOBALS['throw'] === 0) throw new Exception("E:$m"); return true; });
class D { public $id; static $c = 0; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class G {} class O { public $p = 1; public $o; }
function f2($x, $y) { echo 'f '; } function mk() { return new D; }
$tests = [
 'keep1' => function () { $a = 1; try { $a = $v[$k]; } catch (Exception $e) {} return $a; },
 'keep2' => function () { $a = 1; try { $a = $v[$k][$l]; } catch (Exception $e) {} return $a; },
 'keep3' => function () { $a = 1; try { $a = $u; } catch (Exception $e) {} return $a; },
 'keep4' => function () { $a = [1]; try { $a[] = $u; } catch (Exception $e) {} return $a; },
 'keep5' => function () { $a = [1]; try { $a[0] = $v['x']; } catch (Exception $e) {} return $a; },
 'keep6' => function () { $a = 1; try { $a .= $u; } catch (Exception $e) {} return $a; },
 'keep7' => function () { $a = 1; $v = []; try { $a = $v['x']; } catch (Exception $e) {} return $a; },
 'keep8' => function () { $a = 1; $o = new G; try { $a = $o->no; } catch (Exception $e) {} return $a; },
 'keep9' => function () { $a = 1; $v = null; try { $a = $v['x']; } catch (Exception $e) {} return $a; },
];
foreach ($tests as $name => $test) foreach ([0, 1, 2, 3] as $limit) { $GLOBALS["throw"] = $limit;
    D::$c = 0; echo "$name/$limit: ";
    try { $r = $test(); $GLOBALS['throw'] = 0; echo '= ', json_encode($r); } catch (Throwable $e) { $GLOBALS['throw'] = 0; for (; $e; $e = $e->getPrevious()) echo ' ! ', get_class($e), ' ', $e->getMessage(); }
    echo "\n";
}
--EXPECT--
keep1/0: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> = null
keep1/1: <Undefined variable $v> = 1
keep1/2: <Undefined variable $v> <Undefined variable $k> = 1
keep1/3: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> = 1
keep2/0: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> <Undefined variable $l> <Trying to access array offset on null> = null
keep2/1: <Undefined variable $v> = 1
keep2/2: <Undefined variable $v> <Undefined variable $k> = 1
keep2/3: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> = 1
keep3/0: <Undefined variable $u> = null
keep3/1: <Undefined variable $u> = null
keep3/2: <Undefined variable $u> = null
keep3/3: <Undefined variable $u> = null
keep4/0: <Undefined variable $u> = [1,null]
keep4/1: <Undefined variable $u> = [1,null]
keep4/2: <Undefined variable $u> = [1,null]
keep4/3: <Undefined variable $u> = [1,null]
keep5/0: <Undefined variable $v> <Trying to access array offset on null> = [null]
keep5/1: <Undefined variable $v> = [1]
keep5/2: <Undefined variable $v> <Trying to access array offset on null> = [1]
keep5/3: <Undefined variable $v> <Trying to access array offset on null> = [null]
keep6/0: <Undefined variable $u> = "1"
keep6/1: <Undefined variable $u> = "1"
keep6/2: <Undefined variable $u> = "1"
keep6/3: <Undefined variable $u> = "1"
keep7/0: <Undefined array key "x"> = null
keep7/1: <Undefined array key "x"> = 1
keep7/2: <Undefined array key "x"> = null
keep7/3: <Undefined array key "x"> = null
keep8/0: <Undefined property: G::$no> = null
keep8/1: <Undefined property: G::$no> = 1
keep8/2: <Undefined property: G::$no> = null
keep8/3: <Undefined property: G::$no> = null
keep9/0: <Trying to access array offset on null> = null
keep9/1: <Trying to access array offset on null> = 1
keep9/2: <Trying to access array offset on null> = null
keep9/3: <Trying to access array offset on null> = null
