--TEST--
Integers become floats in a small method
--FILE--
<?php
class A{private $k=PHP_INT_MAX;public $m=PHP_INT_MIN;function f($a){return $a+$this->k;}function g(){return $this->m-1;}function h($a){return $this->k*$a;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$r=[$o->f($i),$o->g(),$o->h(3)];}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(0)
  [1]=>
  array(3) {
    [0]=>
    float(9.223372036854776E+18)
    [1]=>
    float(-9.223372036854776E+18)
    [2]=>
    float(2.7670116110564327E+19)
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(0)
  [1]=>
  array(3) {
    [0]=>
    float(9.223372036854778E+18)
    [1]=>
    float(-9.223372036854776E+18)
    [2]=>
    float(2.7670116110564327E+19)
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(0)
  [1]=>
  array(3) {
    [0]=>
    float(9.223372036854778E+18)
    [1]=>
    float(-9.223372036854776E+18)
    [2]=>
    float(2.7670116110564327E+19)
  }
  [2]=>
  NULL
}
