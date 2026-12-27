--TEST--
A small function prints a backtrace after many rounds
--FILE--
<?php
function f($a){if($a==2500)debug_print_backtrace();return $a;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECTF--
#0 %s(3): f(2500)
#1 %s(3): t(3000)
#0 %s(3): f(2500)
#1 %s(3): t(3000)
array(2) {
  [0]=>
  int(4498500)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(4498500)
  [1]=>
  NULL
}
