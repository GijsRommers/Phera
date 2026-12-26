--TEST--
What a statement without an effect reports
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if ($GLOBALS['throw'] && --$GLOBALS['throw'] === 0) throw new Exception("E:$m"); return true; });
class D { public $id; static $c = 0; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class G {} class O { public $p = 1; public $o; }
function f2($x, $y) { echo 'f '; } function mk() { return new D; }
$tests = [
 'coalstmt' => function () { $a ?? $c; },
 'coalfor' => function () { for ($i = 0, ($a ?? $c); $i < 2; $i++, $d ?? $e) echo $i; },
 'ternstmt' => function () { $a = 0; $a ?: $c; $a ? 1 : $d; },
 'varstmt' => function () { $a; },
 'dimstmt' => function () { $a[$k]; },
];
foreach ($tests as $name => $test) foreach ([0, 1, 2, 3] as $limit) { $GLOBALS["throw"] = $limit;
    D::$c = 0; echo "$name/$limit: ";
    try { $r = $test(); $GLOBALS['throw'] = 0; echo '= ', json_encode($r); } catch (Throwable $e) { $GLOBALS['throw'] = 0; for (; $e; $e = $e->getPrevious()) echo ' ! ', get_class($e), ' ', $e->getMessage(); }
    echo "\n";
}
--EXPECT--
coalstmt/0: <Undefined variable $c> = null
coalstmt/1: <Undefined variable $c>  ! Exception E:Undefined variable $c
coalstmt/2: <Undefined variable $c> = null
coalstmt/3: <Undefined variable $c> = null
coalfor/0: <Undefined variable $c> 0<Undefined variable $e> 1<Undefined variable $e> = null
coalfor/1: <Undefined variable $c>  ! Exception E:Undefined variable $c
coalfor/2: <Undefined variable $c> 0<Undefined variable $e>  ! Exception E:Undefined variable $e
coalfor/3: <Undefined variable $c> 0<Undefined variable $e> 1<Undefined variable $e>  ! Exception E:Undefined variable $e
ternstmt/0: <Undefined variable $c> <Undefined variable $d> = null
ternstmt/1: <Undefined variable $c>  ! Exception E:Undefined variable $c
ternstmt/2: <Undefined variable $c> <Undefined variable $d>  ! Exception E:Undefined variable $d
ternstmt/3: <Undefined variable $c> <Undefined variable $d> = null
varstmt/0: = null
varstmt/1: = null
varstmt/2: = null
varstmt/3: = null
dimstmt/0: <Undefined variable $a> <Undefined variable $k> <Trying to access array offset on null> = null
dimstmt/1: <Undefined variable $a>  ! Exception E:Undefined variable $a
dimstmt/2: <Undefined variable $a> <Undefined variable $k>  ! Exception E:Undefined variable $k
dimstmt/3: <Undefined variable $a> <Undefined variable $k> <Trying to access array offset on null>  ! Exception E:Trying to access array offset on null
