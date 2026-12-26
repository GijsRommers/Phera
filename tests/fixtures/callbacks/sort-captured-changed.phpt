--TEST--
A callback that changes its copy of a captured array
--FILE--
<?php
$k=["m"=>1]; $a=range(1,20); usort($a,function($x,$y)use($k){$k["m"]=-$k["m"];$k[]=$x;echo count($k);return ($x<=>$y)*$k["m"];}); echo json_encode($a),json_encode($k);
--EXPECT--
22222222222222222222222222222222222222222222222222222222[20,19,18,17,16,15,14,13,12,11,10,9,8,7,6,5,4,3,2,1]{"m":1}
