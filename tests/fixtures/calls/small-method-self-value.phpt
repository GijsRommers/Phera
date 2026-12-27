--TEST--
A small method gets its own object
--FILE--
<?php
class A{public $me;public $k=1;function f($v){$this->me=$v;return $this;}function g(){return $this->me!==null;}function h(){$this->me=$this;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->f($o);$s+=(int)$o->g();$o->f(null);if($i%9==0){$o->h();$o->f(null);}}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(4)
  [1]=>
  NULL
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(3000)
  [1]=>
  NULL
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(3000)
  [1]=>
  NULL
  [2]=>
  NULL
}
