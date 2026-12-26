--TEST--
The backtrace inside a sort
--FILE--
<?php
function t(){$a=[3,1,2,5,4,9,8];$c=0;usort($a,function($x,$y)use(&$c){if(++$c==4){foreach(debug_backtrace() as $f)echo $f["function"],":",$f["line"]??"-",json_encode(array_map(fn($v)=>is_object($v)?"o":$v,$f["args"]??[])),"
";}return $x<=>$y;});} t();
--EXPECT--
{closure:t():2}:-[3,5]
usort:2[[3,1,2,5,4,9,8],"o"]
t:3[]
