--TEST--
The same closure sorts inside itself
--FILE--
<?php
function s($l,$d){usort($l,function($x,$y)use($d){if($d>0){$z=s([$y,$x],$d-1);}return $x<=>$y;});return $l;} echo json_encode(s([3,1,2,9,4,7,5,8],3));
--EXPECT--
[1,2,3,4,5,7,8,9]
