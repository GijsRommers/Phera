--TEST--
The backtrace in a constructor called through a variable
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
class BT{public $t;function __construct($a=null,...$r){$this->t=array_map(fn($f)=>[$f["function"],$f["class"]??"",$f["type"]??"",$f["line"]??0,$f["args"]??[]],debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS^2));}}class BU{function __construct(public $a=null){}}for($i=0;$i<3;$i++){$c="BT";echo json_encode((new $c(1,2))->t),"\n",json_encode((new $c(...[3,4]))->t),"\n";}
--EXPECT--
[["__construct","BT","->",14,[1,2]]]
[["__construct","BT","->",14,[3,4]]]
[["__construct","BT","->",14,[1,2]]]
[["__construct","BT","->",14,[3,4]]]
[["__construct","BT","->",14,[1,2]]]
[["__construct","BT","->",14,[3,4]]]
