--TEST--
Which object ids are free after a call with variadic or surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class E{public $c;}
function f(...$a){$x=new E;$a[0]->c=new E;$y=new E;}
f(new E,new E);
$n=[new E,new E,new E,new E,new E,new E];
foreach($n as $o)echo spl_object_id($o)," ";
$n=null;
function s($p){$x=new E;$p->c=$x;$x=new E;}
s(new E,new E);
$n=[new E,new E,new E,new E,new E,new E];
foreach($n as $o)echo spl_object_id($o)," ";
echo "\n";
--EXPECT--
3 2 5 6 4 7 6 2 4 5 3 8
