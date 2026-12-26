--TEST--
Other built-ins with short callbacks
--FILE--
<?php
$k=2;$a=range(1,30);echo json_encode([array_map(fn($x)=>$x<=>15,$a),array_filter($a,fn($x)=>($x<=>7)===1),array_reduce($a,fn($c,$x)=>$c+($x<=>$k),0),array_find($a,fn($x)=>$x<=>1),array_any($a,fn($x)=>($x<=>30)==0),array_map(fn(int $x):string=>$x."s",[1,2]),array_map("strtoupper",["a"]),array_filter(["a"=>1,"b"=>2],fn($v,$q)=>$q==="b",1)]);
--EXPECT--
[[-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],{"7":8,"8":9,"9":10,"10":11,"11":12,"12":13,"13":14,"14":15,"15":16,"16":17,"17":18,"18":19,"19":20,"20":21,"21":22,"22":23,"23":24,"24":25,"25":26,"26":27,"27":28,"28":29,"29":30},27,2,true,["1s","2s"],["A"],{"b":2}]
