--TEST--
A small method declares the type of $this
--FILE--
<?php
interface I{}class A implements I{private $a;function a($v):I{$this->a=$v;return $this;}function b():A{return $this;}function c():object{return $this;}function d():?static{return $this;}function e():int{return $this;}function f():Countable{return $this;}}class B extends A{}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new B;$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=$o->a($i)===$o->b()?1:0;$r=$o->c()->d()===$o;if($i==2999||$i==2)try{$o->e();}catch(TypeError $e){echo $e->getMessage();}if($i==2999)$o->f();}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
A::e(): Return value must be of type int, B returnedarray(3) {
  [0]=>
  int(4)
  [1]=>
  bool(true)
  [2]=>
  NULL
}
A::e(): Return value must be of type int, B returnedA::e(): Return value must be of type int, B returnedTypeError:A::f(): Return value must be of type Countable, B returned@2
#0 %s(4): A->f()
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
A::e(): Return value must be of type int, B returnedA::e(): Return value must be of type int, B returnedTypeError:A::f(): Return value must be of type Countable, B returned@2
#0 %s(4): A->f()
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
