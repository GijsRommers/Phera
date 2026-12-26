--TEST--
Sorts of arrays with references
--FILE--
<?php
$x=5;$a=[3,&$x,1,8];usort($a,function($p,$q){return $p<=>$q;});$x=99;echo json_encode($a);$b=[["k"=>&$x],["k"=>3],["k"=>100]];usort($b,fn($p,$q)=>$p["k"]<=>$q["k"]);echo json_encode($b);
--EXPECT--
[1,3,99,8][{"k":3},{"k":99},{"k":100}]
