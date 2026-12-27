--TEST--
An undefined variable as the argument of a small method
--FILE--
<?php
class A{private $k=2;function f($a){return $a+$this->k;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){if($i<2998)$q=1;else unset($q);$s+=$o->f($q);}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(12)
  [1]=>
  NULL
  [2]=>
  NULL
}
[Undefined variable $q@4][Undefined variable $q@4]array(3) {
  [0]=>
  int(8998)
  [1]=>
  NULL
  [2]=>
  NULL
}
[Undefined variable $q@4][Undefined variable $q@4]array(3) {
  [0]=>
  int(8998)
  [1]=>
  NULL
  [2]=>
  NULL
}
