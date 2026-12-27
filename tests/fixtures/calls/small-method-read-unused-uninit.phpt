--TEST--
A small method reads a property without a value for nothing
--FILE--
<?php
class A{private int $k;public $m=1;function f($v){$x=$this->k;$this->m=$v;}function g(){$x=$this->nope;return $this->m+1;}}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<3)echo "[$m@$l]\n";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$r=$o->g();$s+=$r;if($i==2999)$o->f(1);}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
[Undefined property: A::$nope@2]
[Undefined property: A::$nope@2]
[Undefined property: A::$nope@2]
array(3) {
  [0]=>
  int(8)
  [1]=>
  int(2)
  [2]=>
  NULL
}
Error:Typed property A::$k must not be accessed before initialization@2
#0 %s(4): A->f(1)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
Error:Typed property A::$k must not be accessed before initialization@2
#0 %s(4): A->f(1)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
