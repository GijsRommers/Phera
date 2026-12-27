--TEST--
The result of a small function is converted
--FILE--
<?php
function f($a):int{return $a*2;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i>2990?"4":$i);$r=f($i>2990?2.0:$i);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(8943162)
  [1]=>
  int(4)
}
array(2) {
  [0]=>
  int(8943162)
  [1]=>
  int(4)
}
