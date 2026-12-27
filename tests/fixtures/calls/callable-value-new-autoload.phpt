--TEST--
New with a class name in a variable loads the class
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
spl_autoload_register(function($c){echo "[load $c]";if($c==="Late"){eval("class Late{function __construct(public \$z=1){}}");}});for($i=0;$i<3;$i++){t(function(){$c="Late";return new $c(8);});t(function(){$c="Never";return new $c(8);});t(function(){$c="\\Late";return new $c();});}
--EXPECT--
[load Late]{"z":8}
[load Never]Error: Class "Never" not found @14
{"z":1}
{"z":8}
[load Never]Error: Class "Never" not found @14
{"z":1}
{"z":8}
[load Never]Error: Class "Never" not found @14
{"z":1}
