--TEST--
Arrays that are called where they are written with any two values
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
foreach([null,1,"M","N","Nope",[],new O,function(){}] as $w)foreach(["m","s",1,null,"f",[]] as $k)for($j=0;$j<2;$j++){t(fn()=>call_user_func([$w,$k],1));t(fn()=>[$w,$k](1));}
--EXPECT--
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @20
Error: Non-static method M::m() cannot be called statically @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @20
Error: Non-static method M::m() cannot be called statically @20
[1,"M"]
[1,"M"]
[1,"M"]
[1,"M"]
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class M does not have a method "f" @20
Error: Call to undefined method M::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class M does not have a method "f" @20
Error: Call to undefined method M::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method N::m() cannot be called statically @20
Error: Non-static method N::m() cannot be called statically @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method N::m() cannot be called statically @20
Error: Non-static method N::m() cannot be called statically @20
[1,"N"]
[1,"N"]
[1,"N"]
[1,"N"]
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class N does not have a method "f" @20
Error: Call to undefined method N::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class N does not have a method "f" @20
Error: Call to undefined method N::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found @20
Error: Class "Nope" not found @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object @20
Error: First array member is not a valid class name or object @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class O does not have a method "m" @20
Error: Call to undefined method O::m() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class O does not have a method "m" @20
Error: Call to undefined method O::m() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class O does not have a method "s" @20
Error: Call to undefined method O::s() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class O does not have a method "s" @20
Error: Call to undefined method O::s() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
"f3"
"f3"
"f3"
"f3"
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "m" @20
Error: Call to undefined method Closure::m() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "m" @20
Error: Call to undefined method Closure::m() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "s" @20
Error: Call to undefined method Closure::s() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "s" @20
Error: Call to undefined method Closure::s() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "f" @20
Error: Call to undefined method Closure::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class Closure does not have a method "f" @20
Error: Call to undefined method Closure::f() @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method @20
Error: Second array member is not a valid method @20
