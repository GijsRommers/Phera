--TEST--
New with a class name in a variable and an unpacked array of any shape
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
$g=(function(){yield 1;yield 2;})();foreach([[1],[1,2],[1,2,3],[1,2,3,4],[],[5=>1,7=>2],["a"=>1,"c"=>5],["b"=>1],["a"=>1,"zz"=>2],[1,"a"=>2],[1,"c"=>2],["c"=>1,2],[[1,[2]]],new ArrayIterator([1,2]),$g,null,5] as $a)foreach(["P0","PV","PS","PN"] as $c)t(function()use($a,$c){return new $c(...$a);});
--EXPECTF--
{"a":1,"b":2,"c":3}
{"a":[1]}
{"k":[1]}
{"x":5}
{"a":1,"b":2,"c":3}
{"a":[1,2]}
{"k":[1,2]}
{"x":5}
{"a":1,"b":2,"c":3}
{"a":[1,2,3]}
{"k":[1,2,3]}
{"x":5}
{"a":1,"b":2,"c":3}
{"a":[1,2,3,4]}
{"k":[1,2,3,4]}
{"x":5}
ArgumentCountError: Too few arguments to function P0::__construct(), 0 passed in %s on line 14 and at least 1 expected @3
{"a":[]}
ArgumentCountError: Too few arguments to function PS::__construct(), 0 passed in %s on line 14 and at least 1 expected @10
{"x":5}
{"a":1,"b":2,"c":3}
{"a":[1,2]}
{"k":[1,2]}
{"x":5}
{"a":1,"b":2,"c":5}
{"a":{"a":1,"c":5}}
Error: Unknown named parameter $c @14
Error: Unknown named parameter $a @14
ArgumentCountError: P0::__construct(): Argument #1 ($a) not passed @3
{"a":{"b":1}}
ArgumentCountError: PS::__construct(): Argument #1 ($a) not passed @10
Error: Unknown named parameter $b @14
Error: Unknown named parameter $zz @14
{"a":{"a":1,"zz":2}}
Error: Unknown named parameter $zz @14
Error: Unknown named parameter $a @14
Error: Named parameter $a overwrites previous argument @14
{"a":{"0":1,"a":2}}
Error: Named parameter $a overwrites previous argument @14
Error: Unknown named parameter $a @14
{"a":1,"b":2,"c":2}
{"a":{"0":1,"c":2}}
Error: Unknown named parameter $c @14
Error: Unknown named parameter $c @14
Error: Cannot use positional argument after named argument during unpacking @14
Error: Cannot use positional argument after named argument during unpacking @14
Error: Unknown named parameter $c @14
Error: Unknown named parameter $c @14
{"a":[1,[2]],"b":2,"c":3}
{"a":[[1,[2]]]}
{"k":[[1,[2]]]}
{"x":5}
{"a":1,"b":2,"c":3}
{"a":[1,2]}
{"k":[1,2]}
{"x":5}
{"a":1,"b":2,"c":3}
Exception: Cannot traverse an already closed generator @14
Exception: Cannot traverse an already closed generator @14
Exception: Cannot traverse an already closed generator @14
TypeError: Only arrays and Traversables can be unpacked, null given @14
TypeError: Only arrays and Traversables can be unpacked, null given @14
TypeError: Only arrays and Traversables can be unpacked, null given @14
TypeError: Only arrays and Traversables can be unpacked, null given @14
TypeError: Only arrays and Traversables can be unpacked, int given @14
TypeError: Only arrays and Traversables can be unpacked, int given @14
TypeError: Only arrays and Traversables can be unpacked, int given @14
TypeError: Only arrays and Traversables can be unpacked, int given @14
