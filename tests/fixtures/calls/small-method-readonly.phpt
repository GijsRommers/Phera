--TEST--
A small method and a readonly property
--FILE--
<?php
class A{function __construct(private readonly int $k){}function g(){return $this->k+1;}function f($v){$this->k=$v;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A(4);$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=$o->g();if($i==2999)$o->f(1);}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(20)
  [1]=>
  NULL
  [2]=>
  NULL
}
Error:Cannot modify readonly property A::$k@2
#0 %s(4): A->f(1)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
Error:Cannot modify readonly property A::$k@2
#0 %s(4): A->f(1)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
