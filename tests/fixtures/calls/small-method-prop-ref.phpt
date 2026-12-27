--TEST--
Small methods on properties that are references
--FILE--
<?php
class A{public $m=5;function f($a){$this->m=$a;return $this;}function g(){return $this->m+1;}function h(){return ++$this->m;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$y=&$o->m;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->f($i);$s+=$o->g()+$o->h();$r=$y;$y=$i%3;}return [$s,$r,[$y,$o]];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(20)
  [1]=>
  int(4)
  [2]=>
  array(2) {
    [0]=>
    int(0)
    [1]=>
    object(A)#3 (1) {
      ["m"]=>
      int(0)
    }
  }
}
array(3) {
  [0]=>
  int(9003000)
  [1]=>
  int(3000)
  [2]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    object(A)#3 (1) {
      ["m"]=>
      int(2)
    }
  }
}
array(3) {
  [0]=>
  int(9003000)
  [1]=>
  int(3000)
  [2]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    object(A)#3 (1) {
      ["m"]=>
      int(2)
    }
  }
}
