--TEST--
A small function unsets a variable
--FILE--
<?php
function f($a){$b=$a;if($a%50==0)unset($b);return $b;}function g($a){if($a%50==0)unset($a);return $a;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$r=f($i);$s+=$r;$s+=g($i);}return [$s,$r];}var_dump(@t(3000),t(101));
--EXPECTF--

Warning: Undefined variable $b in %s on line 2

Warning: Undefined variable $a in %s on line 2

Warning: Undefined variable $b in %s on line 2

Warning: Undefined variable $a in %s on line 2

Warning: Undefined variable $b in %s on line 2

Warning: Undefined variable $a in %s on line 2
array(2) {
  [0]=>
  int(8820000)
  [1]=>
  int(2999)
}
array(2) {
  [0]=>
  int(9800)
  [1]=>
  NULL
}
