--TEST--
A function with surplus or variadic arguments that runs a long loop
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function s($x){$l=new D("l");$s=0;for($i=0;$i<200000;$i++){$s+=$i%$x;}return $s;}
echo s(7,new D("a"),new D("b")),"\n";
function f(...$a){$s=0;for($i=0;$i<200000;$i++){$s+=$i%3;}return $s;}
echo f(new D("c")),"\n";
class K{function __destruct(){echo "~K ";}function m(...$a){$s=0;for($i=0;$i<200000;$i++){$s+=$i%3;}return $s;}}
echo (new K)->m(new D("e")),"\n";
--EXPECT--
~l ~a ~b 599994
~c 199999
~e ~K 199999
