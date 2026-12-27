--TEST--
New with a class name in a variable respects the scope of the constructor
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
for($k=0;$k<2;$k++){t(fn()=>get_class(PC::mk("PC")));t(fn()=>get_class(PC::mk("PP")));t(fn()=>get_class(PPc::mk("PP",3)));t(fn()=>get_class(PPc::mk("PPc",3)));t(function(){$c="PC";return new $c;});}
--EXPECT--
"PC"
Error: Call to protected PP::__construct() from scope PC @7
"PP"
"PPc"
Error: Call to private PC::__construct() from global scope @14
"PC"
Error: Call to protected PP::__construct() from scope PC @7
"PP"
"PPc"
Error: Call to private PC::__construct() from global scope @14
