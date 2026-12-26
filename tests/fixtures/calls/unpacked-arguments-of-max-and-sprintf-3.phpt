--TEST--
Arrays unpacked into max(), sprintf() and other built-in functions
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
class S{function __toString(){return "str";}}
echo sprintf(...["%s%s",new S,new S]),strlen(...[new S]),"\n";
echo count(array_merge(...[[new D("a")],[new D("b")]])),"\n";
function g(){yield "%s+%s";yield 1;yield new S;}
echo sprintf(...g()),max(...new ArrayIterator([1,5,2])),"\n";
try{max(...5);}catch(Error $e){echo $e->getMessage(),"\n";}
--EXPECT--
strstr3
~a ~b 2
1+str5
Only arrays and Traversables can be unpacked, int given
