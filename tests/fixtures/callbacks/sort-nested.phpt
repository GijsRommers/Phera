--TEST--
Sorts inside the callback of a sort
--FILE--
<?php
$a=[];for($i=0;$i<12;$i++)$a[]=[($i*5)%12,($i*7)%12,$i]; usort($a,function($x,$y){usort($x,fn($p,$q)=>$q<=>$p);usort($y,fn($p,$q)=>$q<=>$p);return $x[0]<=>$y[0]?:$x[1]<=>$y[1];}); echo json_encode($a);
--EXPECT--
[[0,0,0],[6,6,6],[5,7,1],[8,4,4],[4,8,8],[3,9,3],[9,3,9],[10,2,2],[2,10,10],[1,11,5],[11,1,7],[7,5,11]]
