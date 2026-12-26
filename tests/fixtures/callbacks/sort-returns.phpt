--TEST--
Sorts whose callback returns something else than an integer
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
foreach([fn($a,$b)=>$a>$b,fn($a,$b)=>$a-$b+0.5,fn($a,$b)=>(string)($a-$b),fn($a,$b)=>null,fn($a,$b)=>[$a-$b],fn($a,$b)=>$a>$b?"1x":"-1x",fn($a,$b)=>$a%2?$a-$b:($a>$b),fn($a,$b)=>PHP_INT_MIN] as $f){$a=[5,3,9,1,7,2,8,4,6,0];try{usort($a,$f);}catch(Throwable $e){echo $e->getMessage();}echo json_encode($a),"
";}
--EXPECT--

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
[0,1,2,3,4,5,6,7,8,9]
[0,1,2,3,4,5,6,7,8,9]
[0,1,2,3,4,5,6,7,8,9]
[5,3,9,1,7,2,8,4,6,0]
[0,4,6,2,8,7,1,9,3,5]
[0,1,2,3,4,5,6,7,8,9]

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
[0,1,2,3,4,5,6,7,8,9]
[5,3,9,1,7,2,8,4,6,0]
