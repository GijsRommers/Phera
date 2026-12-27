--TEST--
Unpacked arrays in methods called through callables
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
class M{function m($a,$b=2){$z=[$a,$b];return $z;}static function s($a,$b=3){$z=[$a,$b,static::class];return $z;}private function p($a){return "p$a";}function __call($n,$a){return [$n,$a];}static function __callStatic($n,$a){return ["st",$n,$a];}function __invoke($a,$b=4){$z=$a;return [$z,$b];}function in(){$c=[$this,"p"];return [$c(...[1]),call_user_func_array([$this,"p"],[2]),call_user_func_array("self::s",[1])];}}class N extends M{}$o=new M;$n=new N;foreach([[1],[1,2],[],["b"=>1,"a"=>0],[1,2,3]] as $a)foreach([[$o,"m"],[$n,"M"],["M","s"],["N","S"],"N::s","M::m",[$o,"p"],[$o,"zz"],["M","zz"],$o,[$n,"parent::m"],$o->m(...)] as $c){t(fn()=>$c(...$a));t(fn()=>call_user_func_array($c,$a));}t(fn()=>$o->in());t(fn()=>$n->in());
--EXPECTF--
[1,2]
[1,2]
[1,2]
[1,2]
[1,3,"M"]
[1,3,"M"]
[1,3,"N"]
[1,3,"N"]
[1,3,"N"]
[1,3,"N"]
Error: Non-static method M::m() cannot be called statically @15
TypeError: call_user_func_array(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @15
["p",[1]]
["p",[1]]
["zz",[1]]
["zz",[1]]
["st","zz",[1]]
["st","zz",[1]]
[1,4]
[1,4]
["parent::m",[1]]

Deprecated: Callables of the form ["N", "parent::m"] are deprecated in %s on line 15
[1,2]
[1,2]
[1,2]
[1,2]
[1,2]
[1,2]
[1,2]
[1,2,"M"]
[1,2,"M"]
[1,2,"N"]
[1,2,"N"]
[1,2,"N"]
[1,2,"N"]
Error: Non-static method M::m() cannot be called statically @15
TypeError: call_user_func_array(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @15
["p",[1,2]]
["p",[1,2]]
["zz",[1,2]]
["zz",[1,2]]
["st","zz",[1,2]]
["st","zz",[1,2]]
[1,2]
[1,2]
["parent::m",[1,2]]

Deprecated: Callables of the form ["N", "parent::m"] are deprecated in %s on line 15
[1,2]
[1,2]
[1,2]
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::s(), 0 passed in %s on line 15 and at least 1 expected @15
Error: Non-static method M::m() cannot be called statically @15
TypeError: call_user_func_array(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @15
["p",[]]
["p",[]]
["zz",[]]
["zz",[]]
["st","zz",[]]
["st","zz",[]]
ArgumentCountError: Too few arguments to function M::__invoke(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::__invoke(), 0 passed in %s on line 15 and at least 1 expected @15
["parent::m",[]]

Deprecated: Callables of the form ["N", "parent::m"] are deprecated in %s on line 15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
ArgumentCountError: Too few arguments to function M::m(), 0 passed in %s on line 15 and at least 1 expected @15
[0,1]
[0,1]
[0,1]
[0,1]
[0,1,"M"]
[0,1,"M"]
[0,1,"N"]
[0,1,"N"]
[0,1,"N"]
[0,1,"N"]
Error: Non-static method M::m() cannot be called statically @15
TypeError: call_user_func_array(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @15
["p",{"b":1,"a":0}]
["p",{"b":1,"a":0}]
["zz",{"b":1,"a":0}]
["zz",{"b":1,"a":0}]
["st","zz",{"b":1,"a":0}]
["st","zz",{"b":1,"a":0}]
[0,1]
[0,1]
["parent::m",{"b":1,"a":0}]

Deprecated: Callables of the form ["N", "parent::m"] are deprecated in %s on line 15
[0,1]
[0,1]
[0,1]
[1,2]
[1,2]
[1,2]
[1,2]
[1,2,"M"]
[1,2,"M"]
[1,2,"N"]
[1,2,"N"]
[1,2,"N"]
[1,2,"N"]
Error: Non-static method M::m() cannot be called statically @15
TypeError: call_user_func_array(): Argument #1 ($callback) must be a valid callback, non-static method M::m() cannot be called statically @15
["p",[1,2,3]]
["p",[1,2,3]]
["zz",[1,2,3]]
["zz",[1,2,3]]
["st","zz",[1,2,3]]
["st","zz",[1,2,3]]
[1,2]
[1,2]
["parent::m",[1,2,3]]

Deprecated: Callables of the form ["N", "parent::m"] are deprecated in %s on line 15
[1,2]
[1,2]
[1,2]

Deprecated: Use of "self" in callables is deprecated in %s on line 15
["p1","p2",[1,3,"M"]]

Deprecated: Use of "self" in callables is deprecated in %s on line 15
["p1","p2",[1,3,"N"]]
