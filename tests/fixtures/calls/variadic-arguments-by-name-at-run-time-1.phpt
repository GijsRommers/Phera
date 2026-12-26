--TEST--
Variables made by name in functions with variadic and surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function f(...$a){$n="made";$$n=new D("dyn");$l=new D("local");print_r(func_get_args()===$a);echo count(get_defined_vars())," ";}
f(1,2);
echo "\n";
f(new D("a"));
echo "\n";
function g(...$a){extract(["p"=>1,"q"=>2]);$z="r";$$z=3;echo $p,$q,$r,count($a),count(func_get_args()),"\n";unset($a);print_r(func_get_args());}
g(4,5,6);
g();
--EXPECT--
14 ~local ~dyn 
14 ~local ~dyn ~a 
12333
Array
(
    [0] => 4
    [1] => 5
    [2] => 6
)
12300
Array
(
)
