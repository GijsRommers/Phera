--TEST--
A small function counts
--FILE--
<?php
function f($a){$a++;++$a;$b=$a--;return $b+$a;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i);$s+=f($i+0.5);if($i>2990)$s+=f(null);}return [$s,$r];}var_dump(t(3000),t(3000));
--EXPECT--
array(2) {
  [0]=>
  float(18015027)
  [1]=>
  NULL
}
array(2) {
  [0]=>
  float(18015027)
  [1]=>
  NULL
}
