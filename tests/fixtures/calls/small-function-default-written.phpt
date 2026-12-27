--TEST--
A small function that replaces a default value
--FILE--
<?php
function f($a,$b=null){if($b===null)$b=$a;return $a-$b;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i);$s+=f($i,2);$s+=f($i,null);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(4492500)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(4492500)
  [1]=>
  NULL
}
