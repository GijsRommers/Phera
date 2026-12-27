--TEST--
A small function with nullable parameters
--FILE--
<?php
function f(?int $a,?float $b=null){return $a===null?7:$a+($b??1);}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i%3?null:$i);$s+=f($i,1.5);$s+=f($i,2);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  float(10521000)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  float(10521000)
  [1]=>
  NULL
}
