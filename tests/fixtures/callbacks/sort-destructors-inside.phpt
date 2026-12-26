--TEST--
Objects freed inside the callback of a sort
--FILE--
<?php
class P{public $n;public ?int $t=null;private $h=5;public readonly int $r;function __construct($n){$this->n=$n;}function n(){return $this->n;}function __get($k){echo "get($k) ";return 7;}}
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function j($a){return json_encode($a);}
$keep=new D("keep");$l=[["k"=>3],["k"=>1],["k"=>2]];usort($l,function($a,$b){$d=new D($a["k"].$b["k"]);return $a["k"]<=>$b["k"];});echo j($l);echo j(array_map(function($x){$t=new D($x["k"]);$t=null;return $x["k"];},$l));echo j(array_map(function($x){$q=[$x];return $q[0]["k"];},$l));
echo "\n";
--EXPECT--
~31 ~21 ~32 [{"k":1},{"k":2},{"k":3}]~1 ~2 ~3 [1,2,3][1,2,3]
~keep 
