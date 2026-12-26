--TEST--
Which object ids are free after a call with variadic or surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class E{}
function f(...$a){$x=new E;$y=new E;return spl_object_id($y);}
function g($p){$x=new E;return spl_object_id($x);}
echo f(new E,new E)," ";
$n=[new E,new E,new E];
foreach($n as $o)echo spl_object_id($o)," ";
$n=null;
echo "|";
echo g(new E,new E)," ";
$n=[new E,new E,new E,new E];
foreach($n as $o)echo spl_object_id($o)," ";
echo "\n";
--EXPECT--
5 3 2 5 |4 3 4 2 6
