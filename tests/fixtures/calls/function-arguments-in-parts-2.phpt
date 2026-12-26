--TEST--
func_get_args() with defaults, references and unset parameters
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function f($a,$b){$g=func_get_args();$a=null;$b=null;echo "nulled ";$g=null;echo "done ";}
f(new D(1),new D(2));
echo "\n";
function v(...$a){$g=func_get_args();$a=null;echo "nulled ";$g=null;echo "done ";}
v(new D(1),new D(2));
echo "\n";
--EXPECT--
nulled ~1 ~2 done 
nulled done ~1 ~2
