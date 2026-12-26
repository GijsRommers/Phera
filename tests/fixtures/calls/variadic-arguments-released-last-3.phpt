--TEST--
Variadic arguments go after the variables and before $this
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function f(...$a){return $a;}
$r=f(new D("a"),new D("b"));
echo "got ";
$r=null;
echo "\n";
function g(...$a){return $a[0];}
$r=g(new D("c"),new D("d"));
echo "got ";
$r=null;
echo "\n";
f(new D("e"));
echo "\n";
--EXPECT--
got ~a ~b 
~d got ~c 
~e
