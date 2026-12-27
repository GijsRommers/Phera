--TEST--
A private method in an array that is called where it is written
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
$o=new M;$n=new N;$k="p";for($i=0;$i<3;$i++){foreach([$o,$n] as $w){t(fn()=>call_user_func([$w,"p"],$i));t(fn()=>[$w,$k]($i));t(fn()=>call_user_func_array([$w,$k],[$i,7]));t(fn()=>$w->own($k,$i));t(fn()=>$w->cl($k));t(fn()=>M::st($w,$k));$x=5;t(function()use(&$x,$w,$k){return [call_user_func([$w,$k],$x),$x];});}}
--EXPECT--
["p",[0]]
["p",[0]]
["p",[0,7]]
["p0","p0","p0",[0,2],0]
["p1","p2"]
"p5"
[["p",[5]],5]
["p",[0]]
["p",[0]]
["p",[0,7]]
["p0","p0","p0",["N",0,3],0]
["p1","p2"]
"p5"
[["p",[5]],5]
["p",[1]]
["p",[1]]
["p",[1,7]]
["p1","p1","p1",[1,2],1]
["p1","p2"]
"p5"
[["p",[5]],5]
["p",[1]]
["p",[1]]
["p",[1,7]]
["p1","p1","p1",["N",1,3],1]
["p1","p2"]
"p5"
[["p",[5]],5]
["p",[2]]
["p",[2]]
["p",[2,7]]
["p2","p2","p2",[2,2],2]
["p1","p2"]
"p5"
[["p",[5]],5]
["p",[2]]
["p",[2]]
["p",[2,7]]
["p2","p2","p2",["N",2,3],2]
["p1","p2"]
"p5"
[["p",[5]],5]
