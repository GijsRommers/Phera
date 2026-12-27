--TEST--
An undefined variable as the argument of a small function
--FILE--
<?php
function f($a){return $a+1;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){if($i<2998)$q=$i;else unset($q);$s+=f($q);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECTF--

Warning: Undefined variable $q in %s on line 3

Warning: Undefined variable $q in %s on line 3

Warning: Undefined variable $q in %s on line 3

Warning: Undefined variable $q in %s on line 3
array(2) {
  [0]=>
  int(4495503)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  int(4495503)
  [1]=>
  NULL
}
