--TEST--
A sort whose warning becomes an exception
--FILE--
<?php
set_error_handler(function($n,$m){throw new ErrorException($m);}); $a=[];for($i=0;$i<25;$i++)$a[]=$i==13?["z"=>1]:["k"=>($i*11)%25]; try{usort($a,fn($x,$y)=>$x["k"]<=>$y["k"]);}catch(ErrorException $e){echo $e->getMessage(),count($e->getTrace());} echo json_encode($a);
--EXPECT--
Undefined array key "k"3[{"k":0},{"k":11},{"k":5},{"k":2},{"k":24},{"k":10},{"k":21},{"k":4},{"k":1},{"k":6},{"k":3},{"k":7},{"k":22},{"k":8},{"k":19},{"k":16},{"k":13},{"z":1},{"k":15},{"k":12},{"k":23},{"k":9},{"k":20},{"k":17},{"k":14}]
