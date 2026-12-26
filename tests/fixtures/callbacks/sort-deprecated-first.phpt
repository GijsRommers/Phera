--TEST--
A sort whose callback returns booleans
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function t(){for($i=0;$i<3;$i++){$a=[2,1,3,5,4];usort($a,fn($p,$q)=>$p>$q);echo json_encode($a),"
";}} t(); $a=[2,1,3];$c=0;usort($a,function($p,$q)use(&$c){return ++$c>2?$p>$q:$p<=>$q;});echo json_encode($a);
--EXPECT--

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
[1,2,3,4,5]

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
[1,2,3,4,5]

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 3
[1,2,3,4,5]

Deprecated: usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero in FILE on line 4
[1,2,3]
