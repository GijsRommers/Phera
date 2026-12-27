--TEST--
A strict file calls a small function with a union type
--FILE--
<?php declare(strict_types=1);
function f(int|float $a):int|float{return $a+1;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i%2?$i:$i+0.5);$r=f($i);}return [$s,$r];}try{var_dump(t(3000));}catch(TypeError $e){echo $e->getMessage(),$e->getLine();}
--EXPECT--
array(2) {
  [0]=>
  float(4502250)
  [1]=>
  int(3000)
}
