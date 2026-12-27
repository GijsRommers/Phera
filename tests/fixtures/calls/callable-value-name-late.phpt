--TEST--
A name in a variable is found once the function is declared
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
for($k=0;$k<3;$k++){$f="late";t(fn()=>$f(1));t(fn()=>call_user_func($f,2));if($k==1){if(true){function late($x){$z=$x;return "l$z";}}}} eval("function evald(\$q){return \$q*2;}");$e="EVALD";echo $e(4),"\n";echo json_encode([function_exists("late"),function_exists("LATE"),is_callable("evald"),is_callable("nope")]),"\n";
--EXPECT--
Error: Call to undefined function late() @15
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, function "late" not found or invalid function name @15
Error: Call to undefined function late() @15
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, function "late" not found or invalid function name @15
"l1"
"l2"
8
[true,true,true,false]
