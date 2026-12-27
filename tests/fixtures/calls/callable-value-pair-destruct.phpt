--TEST--
The object of a called array is destroyed in time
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
class M{public $v=1;function m($a=0,$b=2){$z=[$a,$b];return $z;}function leaf($a=0){return $a;}function get(){return $this->v;}static function s($a=0){$z=[$a,static::class];return $z;}private function p($a=0){return "p$a";}protected function q($a=0){return "q$a";}function r(&$a){$a++;return $a;}function __call($n,$a){return [$n,$a];}
function own($n,$x){return [call_user_func([$this,$n],$x),[$this,$n]($x),call_user_func_array([$this,$n],[$x]),[$this,"m"]($x),call_user_func([$this,"leaf"],$x)];}
function cl($n){return array_map(fn($x)=>call_user_func([$this,$n],$x),[1,2]);}
static function st($o,$n){return call_user_func([$o,$n],5);}}
class N extends M{function m($a=0,$b=3){return ["N",$a,$b];}private function p($a=0){return "Np$a";}}
class O{private $k=3;function f(){return debug_backtrace()[0]["function"].count(debug_backtrace());}function t($x){throw new Exception("t$x");}}
class DD{function __construct(public $n){}function m($a=0){echo "(m)";return 1;}function leaf(){return 2;}function __destruct(){echo "[d$this->n]";}}function mk($n){return new DD($n);}function g(){for($i=0;$i<3;$i++){$o=new DD("a$i");call_user_func([$o,"m"],$o=null);echo "|";$o=new DD("b$i");echo call_user_func([$o,"leaf"]);[$o,"m"]($o=5);echo "|";call_user_func([mk("c$i"),"m"],1);echo "|";[new DD("e$i"),"leaf"]();echo "\n";}}g();
--EXPECT--
(m)[da0]|2(m)[db0]|(m)[dc0]|[de0]
(m)[da1]|2(m)[db1]|(m)[dc1]|[de1]
(m)[da2]|2(m)[db2]|(m)[dc2]|[de2]
