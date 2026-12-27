--TEST--
A small function returns its argument
--FILE--
<?php
function f($a){return $a;}function g($a,$b){if($b>5)return $a;return $b;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$x="v$i";$r=f($x);$s+=strlen(g($x,$i));$s+=g($i,$i);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(4512384)
  [1]=>
  string(5) "v2999"
}
array(2) {
  [0]=>
  int(4512384)
  [1]=>
  string(5) "v2999"
}
