--TEST--
Small methods with default values
--FILE--
<?php
class A{public $m=5;function f($a=3,$b=null){return $b===null?$a+$this->m:$b;}function g($a,$b=1.5){return $a*$b;}function h($x=[]){$this->m=$x;}function s($a="z"){return $a;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=$o->f()+$o->f($i)+$o->f(1,2)+$o->g($i)+$o->g(2,3);$o->h();$o->h(4);$r=$o->s().$o->s("q");}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  float(93)
  [1]=>
  string(2) "zq"
  [2]=>
  NULL
}
array(3) {
  [0]=>
  float(11303252)
  [1]=>
  string(2) "zq"
  [2]=>
  NULL
}
array(3) {
  [0]=>
  float(11303252)
  [1]=>
  string(2) "zq"
  [2]=>
  NULL
}
