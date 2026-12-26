--TEST--
When surplus and variadic arguments go as an exception leaves the function
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function t(){throw new Exception("t");}
function f(...$a){$l=new D("l");t();}
function s($x){$l=new D("m");t();}
function k($o){f(new D("a"),new D("b"));}
try{k(1);}catch(Exception $e){echo "caught ";}
unset($e);
echo "\n";
try{s(new D("c"),new D("d"));}catch(Exception $e){echo "caught ";}
unset($e);
echo "\n";
--EXPECT--
~l caught ~a ~b 
~m caught ~c ~d
