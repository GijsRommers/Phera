--TEST--
A small method and an unset property
--FILE--
<?php
class A{public $k=2;function f($v){$this->k=$v;return $this;}function g(){return $this->k+1;}function u(){unset($this->k);}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=$o->f($i)->g();if($i%1000==7){$o->u();$r=$o->g();$o->f(3);$o->u();}}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(10)
  [1]=>
  NULL
  [2]=>
  object(A)#3 (1) {
    ["k"]=>
    int(3)
  }
}
[Undefined property: A::$k@2][Undefined property: A::$k@2][Undefined property: A::$k@2]array(3) {
  [0]=>
  int(4501500)
  [1]=>
  int(1)
  [2]=>
  object(A)#3 (1) {
    ["k"]=>
    int(2999)
  }
}
[Undefined property: A::$k@2][Undefined property: A::$k@2][Undefined property: A::$k@2]array(3) {
  [0]=>
  int(4501500)
  [1]=>
  int(1)
  [2]=>
  object(A)#3 (1) {
    ["k"]=>
    int(2999)
  }
}
