--TEST--
Functions called by name with reference parameters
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
$f="fr";$x=1;$l=[5];for($i=0;$i<3;$i++){$f($x);call_user_func($f,$x);call_user_func_array($f,[$x]);call_user_func_array($f,$l);$f(...$l);$q=[&$x];call_user_func_array($f,$q);echo json_encode([$x,$l]),"\n";}
--EXPECTF--

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15
[3,[6]]

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15
[5,[8]]

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15

Warning: fr(): Argument #1 ($a) must be passed by reference, value given in %s on line 15
[7,[10]]
