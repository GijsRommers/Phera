--TEST--
A small method stores an array that the caller changes
--FILE--
<?php
class A{public $l=[1];public $s="ab";function l($v){$this->l=$v;return $this;}function s($v){$this->s=$v;}function gl(){return $this->l;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$x=[$i,2];$o->l($x);$x[]=5;$s+=count($o->l);$y=$o->gl();$y[]=1;$s+=count($o->l);$z="q$i";$o->s($z);$z[0]="Z";$r=[$o->s,$z,$x,$y];}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(16)
  [1]=>
  array(4) {
    [0]=>
    string(2) "q3"
    [1]=>
    string(2) "Z3"
    [2]=>
    array(3) {
      [0]=>
      int(3)
      [1]=>
      int(2)
      [2]=>
      int(5)
    }
    [3]=>
    array(3) {
      [0]=>
      int(3)
      [1]=>
      int(2)
      [2]=>
      int(1)
    }
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(12000)
  [1]=>
  array(4) {
    [0]=>
    string(5) "q2999"
    [1]=>
    string(5) "Z2999"
    [2]=>
    array(3) {
      [0]=>
      int(2999)
      [1]=>
      int(2)
      [2]=>
      int(5)
    }
    [3]=>
    array(3) {
      [0]=>
      int(2999)
      [1]=>
      int(2)
      [2]=>
      int(1)
    }
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(12000)
  [1]=>
  array(4) {
    [0]=>
    string(5) "q2999"
    [1]=>
    string(5) "Z2999"
    [2]=>
    array(3) {
      [0]=>
      int(2999)
      [1]=>
      int(2)
      [2]=>
      int(5)
    }
    [3]=>
    array(3) {
      [0]=>
      int(2999)
      [1]=>
      int(2)
      [2]=>
      int(1)
    }
  }
  [2]=>
  NULL
}
