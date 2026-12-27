--TEST--
The result of a small function replaces an object
--FILE--
<?php
$c=0;class D{function __destruct(){global $c;$c++;}}function f($a){return $a+1;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){if($i%100==0)$r=new D;$r=f($i);$s+=$GLOBALS["c"];}return [$s,$r];}var_dump(t(3000));
--EXPECT--
array(2) {
  [0]=>
  int(46500)
  [1]=>
  int(3000)
}
