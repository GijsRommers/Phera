--TEST--
A sort that is long enough to let others run
--FILE--
<?php
class P{public $n;public ?int $t=null;private $h=5;public readonly int $r;function __construct($n){$this->n=$n;}function n(){return $this->n;}function __get($k){echo "get($k) ";return 7;}}
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function j($a){return json_encode($a);}
$l=[];for($i=0;$i<30000;$i++)$l[]=["k"=>($i*7919)%30011];usort($l,fn($a,$b)=>$a["k"]<=>$b["k"]);$ok=true;for($i=1;$i<30000;$i++)if($l[$i-1]["k"]>$l[$i]["k"])$ok=false;var_dump($ok);$m=array_map(fn($x)=>$x["k"]*2,$l);echo array_sum($m),count(array_filter($l,fn($x)=>$x["k"]%2==0));$s=[];for($i=0;$i<12000;$i++)$s[]="k".(($i*7919)%12007);usort($s,"strcmp");$c=$s;sort($c,SORT_STRING);var_dump($c===$s);
echo "\n";
--EXPECT--
bool(true)
90029491215000bool(true)
