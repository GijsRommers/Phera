--TEST--
A small setter in a strict file
--FILE--
<?php
declare(strict_types=1);class A{public float $k=2;public int $n=1;function k(int $v){$this->n=$v;}function f(float $v){$this->k=$v;return $v;}function g($v):float{return $this->n+$v;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->f($i);$r=[$o->f(3),$o->g(1)];$o->k($i<2990?$i:1.5);}return [$s,$r,$o];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(0)
  [1]=>
  array(2) {
    [0]=>
    float(3)
    [1]=>
    float(3)
  }
  [2]=>
  object(A)#3 (2) {
    ["k"]=>
    float(3)
    ["n"]=>
    int(3)
  }
}
TypeError:A::k(): Argument #1 ($v) must be of type int, float given, called in %s on line 4@2
#0 %s(4): A->k(1.5)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
TypeError:A::k(): Argument #1 ($v) must be of type int, float given, called in %s on line 4@2
#0 %s(4): A->k(1.5)
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
