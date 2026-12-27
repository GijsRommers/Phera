--TEST--
A small method on a lazy object
--FILE--
<?php
$quiet=0;class A{public int $k=1;public $z;function g(){return $this->k+1;}function f($v){$this->k=$v;return $this;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$c=new ReflectionClass("A");$s=0;$r=null;for($i=0;$i<$n;$i++){$q=$c->newLazyGhost(function($x){echo $GLOBALS["quiet"]++<3?"init ":"";$x->k=9;});$s+=$q->g();$p=$c->newLazyProxy(function($x){return new A;});$p->f(4);$s+=$p->g()+$o->f($i)->g();$r=$p->k;}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
init init init array(3) {
  [0]=>
  int(70)
  [1]=>
  int(4)
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(4546500)
  [1]=>
  int(4)
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(4546500)
  [1]=>
  int(4)
  [2]=>
  NULL
}
