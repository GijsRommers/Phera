--TEST--
Unpacked arrays in a function with types
--FILE--
<?php
function t($f){try{$r=$f();echo json_encode($r),"\n";}catch(Throwable $e){echo get_class($e),": ",$e->getMessage()," @",$e->getLine(),"\n";}}
class P0{function __construct(public $a,public $b=2,public $c=3){}}
class PT{function __construct(public int $a,protected ?string $b=null,private float $c=1.5){}function g(){return [$this->a,$this->b,$this->c];}}
class PV{public $a;function __construct(...$a){$this->a=$a;}}
class PR{public $r;function __construct(&$a){$a++;$this->r=&$a;}}
class PN{public $x=5;} class PC{private function __construct(){} static function mk($c){return new $c();}}
class PP{protected function __construct(public $v=1){}} class PPc extends PP{static function mk($c,...$a){return new $c(...$a);}}
abstract class PA{} interface PI{} trait PTr{} enum PE{case A;}
class PS{static $n=0;function __construct($a,$b="d"){self::$n++;$this->k=func_get_args();}public $k;}
class PD{function __construct(public $v=0){echo "[c$v]";}function __destruct(){echo "[d",$this->v,"]";}}
class PX extends Exception{function __construct($m,public $extra=null){parent::__construct($m,7);}}
class PThrow{function __construct($a){throw new LogicException("no $a");}function __destruct(){echo "[never]";}}
function f1($a){return $a;}function f2($a,$b=2){$z=[$a,$b];return $z;}function Mixed_Case($x=0){return "mc$x";}function fr(&$a){$a++;return $a;}function fv(...$a){return $a;}function ft(int $a,?P0 $o=null){$z=$a+1;return $z;}function fg($n){for($i=0;$i<$n;$i++)yield $i;}function fs(){static $n=0;return ++$n;}function fa(){return func_get_args();}function bt(){return array_map(fn($f)=>[$f["function"],$f["line"]??0,$f["args"]],debug_backtrace(0));}
$l=[[1],[1,2],[],[1,2,3],[1,2,3,4],[3=>1,9=>2],["a"=>1],["b"=>2,"a"=>1],["b"=>2],["x"=>1],[1,"b"=>5],[1,"a"=>5],["7"],["x"],[null],[1.5],[true],[new P0(1)],[1,new P0(2)],[1,new PN],[[1],[2]]];foreach($l as $a){t(fn()=>ft(...$a));t(fn()=>call_user_func_array("ft",$a));$f="ft";t(fn()=>$f(...$a));t(fn()=>ft(0,...$a));}
--EXPECTF--
2
2
2
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
ArgumentCountError: Too few arguments to function ft(), 0 passed in %s on line 15 and at least 1 expected @14
ArgumentCountError: Too few arguments to function ft(), 0 passed in %s on line 15 and at least 1 expected @14
ArgumentCountError: Too few arguments to function ft(), 0 passed in %s on line 15 and at least 1 expected @14
1
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
2
2
2
Error: Named parameter $a overwrites previous argument @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Unknown named parameter $b @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
8
8
8
TypeError: ft(): Argument #2 ($o) must be of type ?P0, string given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, string given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, string given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, string given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, string given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, null given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, null given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, null given, called in %s on line 15 @14
1

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 14
2

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 14
2

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 14
2
TypeError: ft(): Argument #2 ($o) must be of type ?P0, float given, called in %s on line 15 @14
2
2
2
TypeError: ft(): Argument #2 ($o) must be of type ?P0, true given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, P0 given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, P0 given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, P0 given, called in %s on line 15 @14
1
2
2
2
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, PN given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, PN given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, PN given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, int given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, array given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, array given, called in %s on line 15 @14
TypeError: ft(): Argument #1 ($a) must be of type int, array given, called in %s on line 15 @14
TypeError: ft(): Argument #2 ($o) must be of type ?P0, array given, called in %s on line 15 @14
