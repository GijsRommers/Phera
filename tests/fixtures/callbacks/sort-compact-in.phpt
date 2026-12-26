--TEST--
A callback of a sort that makes variables by name
--FILE--
<?php
$a=[3,1,2]; usort($a,function($x,$y){extract(["q"=>$x-$y]);return $q;}); echo json_encode($a); usort($a,function($x,$y){$v="x";return $y<=>$$v;}); echo json_encode($a);
--EXPECT--
[1,2,3][3,2,1]
