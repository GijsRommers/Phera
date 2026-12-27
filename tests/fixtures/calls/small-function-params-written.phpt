--TEST--
A small function that changes its parameters
--FILE--
<?php
function f($a,$b){$a+=$b;$a*=2;$b--;return $a-$b;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i,3);$s+=f($s%7,$i);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(13528480)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(13528480)
  [1]=>
  NULL
}
