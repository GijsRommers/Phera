--TEST--
A small setter destroys the old value in time
--FILE--
<?php
class D{function __construct(public $n){}function __destruct(){echo "d{$this->n} ";}}class A{public $k=null;function f($v){$this->k=$v;}function g($v){$this->k=$v;return $this;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){if($i%600==0){$o->f(new D($i));$o->f(new D(-$i));$o->g(null)->g(new D(5));echo "| ";$o->f(1);echo "; ";}else $o->f($i);$s++;}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
d0 d0 | d5 ; array(3) {
  [0]=>
  int(4)
  [1]=>
  NULL
  [2]=>
  NULL
}
d0 d0 | d5 ; d600 d-600 | d5 ; d1200 d-1200 | d5 ; d1800 d-1800 | d5 ; d2400 d-2400 | d5 ; array(3) {
  [0]=>
  int(3000)
  [1]=>
  NULL
  [2]=>
  NULL
}
d0 d0 | d5 ; d600 d-600 | d5 ; d1200 d-1200 | d5 ; d1800 d-1800 | d5 ; d2400 d-2400 | d5 ; array(3) {
  [0]=>
  int(3000)
  [1]=>
  NULL
  [2]=>
  NULL
}
