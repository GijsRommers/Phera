--TEST--
A callback that changes the array being sorted
--FILE--
<?php
$a=range(1,20); usort($a,function($x,$y)use(&$a){$a[]=1;return $y<=>$x;}); echo json_encode($a);
--EXPECT--
[20,19,18,17,16,15,14,13,12,11,10,9,8,7,6,5,4,3,2,1]
