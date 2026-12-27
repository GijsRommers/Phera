--TEST--
Small methods and private properties with the same name
--FILE--
<?php
class A{private $k=1;function a(){return $this->k+1;}function sa($v){$this->k=$v;}}class B extends A{private $k="b";public $z=0;function b(){return $this->k!==null;}function sb($v){$this->k=$v;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new B;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->sa($i);$o->sb(-$i);$s+=$o->a();$r=$o->b();}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(10)
  [1]=>
  bool(true)
  [2]=>
  object(B)#3 (3) {
    ["k":"A":private]=>
    int(3)
    ["k":"B":private]=>
    int(-3)
    ["z"]=>
    int(0)
  }
}
array(3) {
  [0]=>
  int(4501500)
  [1]=>
  bool(true)
  [2]=>
  object(B)#3 (3) {
    ["k":"A":private]=>
    int(2999)
    ["k":"B":private]=>
    int(-2999)
    ["z"]=>
    int(0)
  }
}
array(3) {
  [0]=>
  int(4501500)
  [1]=>
  bool(true)
  [2]=>
  object(B)#3 (3) {
    ["k":"A":private]=>
    int(2999)
    ["k":"B":private]=>
    int(-2999)
    ["z"]=>
    int(0)
  }
}
