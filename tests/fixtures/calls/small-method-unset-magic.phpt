--TEST--
A small method and __get for an unset property
--FILE--
<?php
class A{public $k=2;public $log=0;function f($v){$this->k=$v;}function g(){return $this->k+1;}function u(){unset($this->k);}function __get($n){$this->log++;return 41;}function __set($n,$v){$this->log+=100;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->f($i);$s+=$o->g();if($i%1000==7){$o->u();$r=$o->g();}}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(10)
  [1]=>
  NULL
  [2]=>
  object(A)#3 (2) {
    ["k"]=>
    int(3)
    ["log"]=>
    int(0)
  }
}
array(3) {
  [0]=>
  int(125700)
  [1]=>
  int(42)
  [2]=>
  object(A)#3 (1) {
    ["log"]=>
    int(302195)
  }
}
array(3) {
  [0]=>
  int(125700)
  [1]=>
  int(42)
  [2]=>
  object(A)#3 (1) {
    ["log"]=>
    int(302195)
  }
}
