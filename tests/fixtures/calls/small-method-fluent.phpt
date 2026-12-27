--TEST--
Small methods that return $this
--FILE--
<?php
class A{private $a;private $b;function a($v):static{$this->a=$v;return $this;}function b($v):self{$this->b=$v;return $this;}function me(){return $this;}function __destruct(){echo "~";}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$r=$o->a($i)->b($i);$s+=$r===$o->me()?1:0;$o=$o->a(1);if($i%1000==0){$r=(new A)->a(5)->b(6);$r=null;(new A)->a(1);$q=(new A)->me();$q=1;}}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
~~~array(3) {
  [0]=>
  int(4)
  [1]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(3)
  }
  [2]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(3)
  }
}
~~~~~~~~~~array(3) {
  [0]=>
  int(3000)
  [1]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(2999)
  }
  [2]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(2999)
  }
}
~~~~~~~~~~array(3) {
  [0]=>
  int(3000)
  [1]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(2999)
  }
  [2]=>
  object(A)#3 (2) {
    ["a":"A":private]=>
    int(1)
    ["b":"A":private]=>
    int(2999)
  }
}
~
