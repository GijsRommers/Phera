--TEST--
Integers become floats in a small function
--FILE--
<?php
function f($a,$b){return $a+$b;}function g($a){return $a*$a;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$r=f(PHP_INT_MAX-1000,$i);$s+=g($i*1000000);$r=g($r);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  float(8.995500500000015E+21)
  [1]=>
  float(8.507059173023465E+37)
}
array(2) {
  [0]=>
  float(8.995500500000015E+21)
  [1]=>
  float(8.507059173023465E+37)
}
