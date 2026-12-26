--TEST--
Every undefined operand of a call, an array or a concatenation is reported in order
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if ($GLOBALS['throw'] && --$GLOBALS['throw'] === 0) throw new Exception("E:$m"); return true; });
class D { public $id; static $c = 0; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class G {} class O { public $p = 1; public $o; }
function f2($x, $y) { echo 'f '; } function mk() { return new D; }
$tests = [
 'arg' => function () { f2($u, $v[$k]); },
 'arg2' => function () { f2($v[$k], $u); },
 'arg3' => function () { $x = [$u, $v[$k][$l]]; return $x; },
 'arg4' => function () { $q = $u . $v[$k]; return $q; },
 'arg5' => function () { $q = $u; $r = $v[$k]; return [$q, $r]; },
];
foreach ($tests as $name => $test) foreach ([0, 1, 2, 3] as $limit) { $GLOBALS["throw"] = $limit;
    D::$c = 0; echo "$name/$limit: ";
    try { $r = $test(); $GLOBALS['throw'] = 0; echo '= ', json_encode($r); } catch (Throwable $e) { $GLOBALS['throw'] = 0; for (; $e; $e = $e->getPrevious()) echo ' ! ', get_class($e), ' ', $e->getMessage(); }
    echo "\n";
}
--EXPECT--
arg/0: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> f = null
arg/1: <Undefined variable $u>  ! Exception E:Undefined variable $u
arg/2: <Undefined variable $u> <Undefined variable $v>  ! Exception E:Undefined variable $v
arg/3: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k>  ! Exception E:Undefined variable $k
arg2/0: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> <Undefined variable $u> f = null
arg2/1: <Undefined variable $v>  ! Exception E:Undefined variable $v
arg2/2: <Undefined variable $v> <Undefined variable $k>  ! Exception E:Undefined variable $k
arg2/3: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null>  ! Exception E:Trying to access array offset on null
arg3/0: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> <Undefined variable $l> <Trying to access array offset on null> = [null,null]
arg3/1: <Undefined variable $u>  ! Exception E:Undefined variable $u
arg3/2: <Undefined variable $u> <Undefined variable $v>  ! Exception E:Undefined variable $v
arg3/3: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k>  ! Exception E:Undefined variable $k
arg4/0: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> <Undefined variable $u> = ""
arg4/1: <Undefined variable $v>  ! Exception E:Undefined variable $v
arg4/2: <Undefined variable $v> <Undefined variable $k>  ! Exception E:Undefined variable $k
arg4/3: <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null>  ! Exception E:Trying to access array offset on null
arg5/0: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k> <Trying to access array offset on null> = [null,null]
arg5/1: <Undefined variable $u>  ! Exception E:Undefined variable $u
arg5/2: <Undefined variable $u> <Undefined variable $v>  ! Exception E:Undefined variable $v
arg5/3: <Undefined variable $u> <Undefined variable $v> <Undefined variable $k>  ! Exception E:Undefined variable $k
