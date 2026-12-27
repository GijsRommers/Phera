--TEST--
Unpacked arrays of any shape in a function with an optional parameter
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
$l=[[1],[1,2],[],[1,2,3],[1,2,3,4],[3=>1,9=>2],["a"=>1],["b"=>2,"a"=>1],["b"=>2],["x"=>1],[1,"b"=>5],[1,"a"=>5],["7"],["x"],[null],[1.5],[true],[new P0(1)],[1,new P0(2)],[1,new PN],[[1],[2]]];foreach($l as $a){t(fn()=>f2(...$a));t(fn()=>call_user_func_array("f2",$a));$f="f2";t(fn()=>$f(...$a));t(fn()=>f2(0,...$a));}
--EXPECTF--
[1,2]
[1,2]
[1,2]
[0,1]
[1,2]
[1,2]
[1,2]
[0,1]
ArgumentCountError: Too few arguments to function f2(), 0 passed in %s on line 15 and at least 1 expected @14
ArgumentCountError: Too few arguments to function f2(), 0 passed in %s on line 15 and at least 1 expected @14
ArgumentCountError: Too few arguments to function f2(), 0 passed in %s on line 15 and at least 1 expected @14
[0,2]
[1,2]
[1,2]
[1,2]
[0,1]
[1,2]
[1,2]
[1,2]
[0,1]
[1,2]
[1,2]
[1,2]
[0,1]
[1,2]
[1,2]
[1,2]
Error: Named parameter $a overwrites previous argument @15
[1,2]
[1,2]
[1,2]
Error: Named parameter $a overwrites previous argument @15
ArgumentCountError: f2(): Argument #1 ($a) not passed @14
ArgumentCountError: f2(): Argument #1 ($a) not passed @14
ArgumentCountError: f2(): Argument #1 ($a) not passed @14
[0,2]
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
Error: Unknown named parameter $x @15
[1,5]
[1,5]
[1,5]
Error: Named parameter $b overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
Error: Named parameter $a overwrites previous argument @15
["7",2]
["7",2]
["7",2]
[0,"7"]
["x",2]
["x",2]
["x",2]
[0,"x"]
[null,2]
[null,2]
[null,2]
[0,null]
[1.5,2]
[1.5,2]
[1.5,2]
[0,1.5]
[true,2]
[true,2]
[true,2]
[0,true]
[{"a":1,"b":2,"c":3},2]
[{"a":1,"b":2,"c":3},2]
[{"a":1,"b":2,"c":3},2]
[0,{"a":1,"b":2,"c":3}]
[1,{"a":2,"b":2,"c":3}]
[1,{"a":2,"b":2,"c":3}]
[1,{"a":2,"b":2,"c":3}]
[0,1]
[1,{"x":5}]
[1,{"x":5}]
[1,{"x":5}]
[0,1]
[[1],[2]]
[[1],[2]]
[[1],[2]]
[0,[1]]
