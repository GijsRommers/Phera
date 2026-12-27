--TEST--
A small setter gets the wrong type after many rounds
--FILE--
<?php
class A{private int $k=2;function k($v){$this->k=$v;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->k($i);if($i>2990)$o->k("x");}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(0)
  [1]=>
  NULL
  [2]=>
  object(A)#3 (1) {
    ["k":"A":private]=>
    int(3)
  }
}
TypeError:Cannot assign string to property A::$k of type int@2
#0 %s(4): A->k('x')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
TypeError:Cannot assign string to property A::$k of type int@2
#0 %s(4): A->k('x')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
