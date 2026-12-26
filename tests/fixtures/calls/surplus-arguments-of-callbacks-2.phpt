--TEST--
Surplus and variadic arguments of callbacks
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
array_map(function($x){$l=new D("l");echo "c ";},[new D("a"),new D("b")],[1,2]);
echo "\n";
$f=function(...$a){$l=new D("m");echo count($a);};
array_map($f,[1,2],[3,4]);
echo "\n";
call_user_func($f,new D("x"),new D("y"));
echo "\n";
call_user_func_array($f,[new D("p")]);
echo "\n";
--EXPECT--
c ~l c ~l ~a ~b 
2~m 2~m 
2~m ~x ~y 
1~m ~p
