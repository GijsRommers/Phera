--TEST--
Sorts whose callback declares what it returns
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
foreach(["int"=>fn($a,$b):int=>$a<=>$b,"float"=>fn($a,$b):float=>$a-$b,"string"=>fn($a,$b):string=>$a<=>$b,"bool"=>fn($a,$b):bool=>$a>$b,"mixed"=>fn($a,$b):mixed=>$a<=>$b,"?int"=>fn($a,$b):?int=>$a==$b?null:$a-$b] as $n=>$f){$a=[5,3,9,1,7,2,8];usort($a,$f);echo $n,json_encode($a),"
";}
--EXPECT--
int[1,2,3,5,7,8,9]
float[1,2,3,5,7,8,9]
string[1,2,3,5,7,8,9]

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
bool[1,2,3,5,7,8,9]
mixed[1,2,3,5,7,8,9]
?int[1,2,3,5,7,8,9]
