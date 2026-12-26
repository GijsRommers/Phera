--TEST--
A sort that meets a value its callback refuses
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
$a=range(1,30); $a[17]="x"; try{usort($a,fn(int $a,int $b):int=>$b<=>$a);}catch(TypeError $e){echo preg_replace("/called in.*/","",$e->getMessage()),"
",$e->getLine(),"
";} echo json_encode($a),"
";
--EXPECT--
{closure:FILE:3}(): Argument #1 ($a) must be of type int, string given
3
[2,15,19,20,21,22,23,24,25,26,27,28,29,30,16,1,3,4,5,6,7,8,9,10,11,12,13,14,17,"x"]
