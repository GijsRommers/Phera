--TEST--
strcasecmp keeps the order of equal strings
--FILE--
<?php
class P{public $n;public ?int $t=null;private $h=5;public readonly int $r;function __construct($n){$this->n=$n;}function n(){return $this->n;}function __get($k){echo "get($k) ";return 7;}}
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function j($a){return json_encode($a);}
$a=["B"=>"x","a"=>"X","c"=>"x","d"=>"W"];uasort($a,"strcasecmp");echo j($a);uasort($a,"strcmp");echo j($a);$a=["a","A","b","B","a"];usort($a,"strcasecmp");echo j($a);
echo "\n";
--EXPECT--
{"d":"W","B":"x","a":"X","c":"x"}{"d":"W","a":"X","B":"x","c":"x"}["a","A","a","b","B"]
