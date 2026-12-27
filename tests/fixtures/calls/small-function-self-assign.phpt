--TEST--
The result of a small function replaces its argument
--FILE--
<?php
function f($a){return $a+1;}function g($a,$b){return $a-$b;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s=f($s);$s=g($s*2,$s);$r=$s;$r=g($r,$r=5);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(3000)
  [1]=>
  int(2995)
}
array(2) {
  [0]=>
  int(3000)
  [1]=>
  int(2995)
}
