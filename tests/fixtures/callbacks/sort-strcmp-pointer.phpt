--TEST--
The array pointer after a sort by strcmp
--FILE--
<?php
class P{public $n;public ?int $t=null;private $h=5;public readonly int $r;function __construct($n){$this->n=$n;}function n(){return $this->n;}function __get($k){echo "get($k) ";return 7;}}
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function j($a){return json_encode($a);}
$a=["c","a","b"];next($a);next($a);$b=$a;usort($a,"strcmp");echo current($a),key($a),current($b);$a[]="z";echo j($a);uasort($a,"strcasecmp");echo current($a);$a[]="y";echo j($a);
echo "\n";
--EXPECT--
a0b["a","b","c","z"]a["a","b","c","z","y"]
