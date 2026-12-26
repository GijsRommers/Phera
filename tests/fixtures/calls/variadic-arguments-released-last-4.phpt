--TEST--
Variadic arguments go after the variables and before $this
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
class K{public $a;function __construct(...$a){$this->a=$a;$a=[];$l=new D("l");echo func_num_args();}}
$k=new K(1,new D("a"));
echo count($k->a),"\n";
$k=null;
echo "\n";
class S{function __construct($x){$l=new D("m");echo func_num_args();}}
new S(1,new D("s"));
echo "\n";
class T{function __construct(...$a){throw new Exception(count(func_get_args()));}function __destruct(){echo "never";}}
try{new T(1,2);}catch(Exception $e){echo $e->getMessage(),"\n";}
--EXPECT--
2~l 2
~a 
2~m ~s 
2
