--TEST--
The receiver of a small method is destroyed in time
--FILE--
<?php
class A{public $k=1;function f($v){$this->k=$v;return 1;}function g(){return $this->k+1;}function __destruct(){echo "k{$this->k} ";}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){if($i%700==0){$r=(new A)->g();echo "a ";$s+=(new A)->f($i);echo "b ";$r=new A;$r=$r->g();echo "c ";$r=new A;$r=$o->g();}else $s+=$o->g();}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
k1 a k0 b k1 c k1 k1 array(3) {
  [0]=>
  int(7)
  [1]=>
  int(2)
  [2]=>
  NULL
}
k1 a k0 b k1 c k1 k1 a k700 b k1 c k1 k1 a k1400 b k1 c k1 k1 a k2100 b k1 c k1 k1 a k2800 b k1 c k1 k1 array(3) {
  [0]=>
  int(5995)
  [1]=>
  int(2)
  [2]=>
  NULL
}
k1 a k0 b k1 c k1 k1 a k700 b k1 c k1 k1 a k1400 b k1 c k1 k1 a k2100 b k1 c k1 k1 a k2800 b k1 c k1 k1 array(3) {
  [0]=>
  int(5995)
  [1]=>
  int(2)
  [2]=>
  NULL
}
