--TEST--
A small function compares types
--FILE--
<?php
function f($a){if($a===5)return 1;if($a===5.0)return 2;if($a===null)return 3;if($a===true)return 4;return 0;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i%7);$s+=f((float)($i%7));$s+=f(null);$s+=f(true);$s+=f("5");$s+=f([5]);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(22284)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(22284)
  [1]=>
  NULL
}
