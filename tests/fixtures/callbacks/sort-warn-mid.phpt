--TEST--
A sort whose callback warns about a missing key
--FILE--
<?php
set_error_handler(function($n,$m){echo "[$m]";return true;}); $a=[];for($i=0;$i<25;$i++)$a[]=$i==13?["z"=>1]:["k"=>($i*11)%25]; usort($a,fn($x,$y)=>$x["k"]<=>$y["k"]); echo json_encode($a);
--EXPECT--
[Undefined array key "k"][Undefined array key "k"][Undefined array key "k"][Undefined array key "k"][{"k":0},{"z":1},{"k":1},{"k":2},{"k":3},{"k":4},{"k":5},{"k":6},{"k":7},{"k":8},{"k":9},{"k":10},{"k":11},{"k":12},{"k":13},{"k":14},{"k":15},{"k":16},{"k":17},{"k":19},{"k":20},{"k":21},{"k":22},{"k":23},{"k":24}]
