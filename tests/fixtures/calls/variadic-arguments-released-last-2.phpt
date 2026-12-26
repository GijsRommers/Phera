--TEST--
Variadic arguments go after the variables and before $this
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function f(...$a){$a[0]=new D("new");echo "changed ";}
f(new D("a"),new D("b"));
echo "\n";
--EXPECT--
changed ~new ~a ~b
