--TEST--
A counter in a small method becomes a float
--FILE--
<?php
class A{public int $n=PHP_INT_MAX-5;public $m=PHP_INT_MAX-5;function a(){return ++$this->n;}function b(){return $this->m++;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$r=$o->b();if($i>2990||$i<3)$s+=$o->a()%7;}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(12)
  [1]=>
  int(9223372036854775805)
  [2]=>
  object(A)#3 (2) {
    ["n"]=>
    int(9223372036854775805)
    ["m"]=>
    int(9223372036854775806)
  }
}
TypeError:Cannot increment property A::$n of type int past its maximal value@2
#0 %s(4): A->a()
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
TypeError:Cannot increment property A::$n of type int past its maximal value@2
#0 %s(4): A->a()
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
