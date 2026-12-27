--TEST--
The answer of a small method goes to a reference
--FILE--
<?php
class A{public $m=5;public $c=0;function g(){return $this->m+1;}function h(){return ++$this->c;}function me(){return $this;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$x=&$r;$r=$o->g();$x=$o->h();$s+=$x;$y=&$s;$q=[];$q[0]=&$z;$z=$o->me();$z=$o->h();}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(16)
  [1]=>
  int(7)
  [2]=>
  object(A)#3 (2) {
    ["m"]=>
    int(5)
    ["c"]=>
    int(8)
  }
}
array(3) {
  [0]=>
  int(9000000)
  [1]=>
  int(5999)
  [2]=>
  object(A)#3 (2) {
    ["m"]=>
    int(5)
    ["c"]=>
    int(6000)
  }
}
array(3) {
  [0]=>
  int(9000000)
  [1]=>
  int(5999)
  [2]=>
  object(A)#3 (2) {
    ["m"]=>
    int(5)
    ["c"]=>
    int(6000)
  }
}
