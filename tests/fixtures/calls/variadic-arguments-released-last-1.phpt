--TEST--
Variadic arguments go after the variables and before $this
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function f(...$a){$l=new D("local");echo "body ";}
f(new D("a"),new D("b"));
echo "\n";
f();
echo "\n";
function g($x,...$a){$l=new D("l1");$m=new D("l2");}
g(new D("x"),new D("y"),new D("z"));
echo "\n";
--EXPECT--
body ~local ~a ~b 
body ~local 
~x ~l1 ~l2 ~y ~z
