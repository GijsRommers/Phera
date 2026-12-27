--TEST--
Small functions that call small functions
--FILE--
<?php
function f($a){return $a+1;}function g($a){return f($a)*2;}function h($a,$b=3){return g($a)+f($b);}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=h($i);$s+=h(f($i),g(2));}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(18045000)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(18045000)
  [1]=>
  NULL
}
