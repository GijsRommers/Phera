<?php
function add2($a,$b=2){return $a+$b;}
function three($a,$b=5,$c=7){return $a*100+$b*10+$c;}
function opt($a,$b=null,$c=[],$d=1.5,$e=true){return [$a,$b,$c,$d,$e];}
function str($a,$b="def",$c=1){return $a.$b.$c;}
function cst($a,$b=PHP_INT_SIZE,$c=1){return $a+$b+$c;}
function big($a,$b=9999999999,$c=1){return $a+$b+$c;}
function typed(int $a,float $b=1,?string $c=null,int $d=4):float{return $a+$b+$d+strlen($c??'');}
function boom($x,$y=0){if($x==2900)throw new Exception("boom $x $y");return $x;}
function tr($x,$y=3,$z=4){if($x==2500){debug_print_backtrace();foreach(debug_backtrace() as $f)echo $f['line']??'-',basename($f['file']??''),$f['function'],json_encode($f['args']),"\n";}return 1;}
function byref(&$x,$y=1){$x+=$y;return $x;}
function va($a,...$r){return $a+count($r);}
function fga($a,$b=2,$c=3){return count(func_get_args())*$a;}
function gen($a){yield $a;yield $a+1;}
function &refret(array $a){return $a;}
function fact($n,$acc=1){return $n<2?$acc:fact($n-1,$acc*$n%1000003);}
function fin($x,$y=1){try{if($x%1000==0)throw new Exception("e");return $x+$y;}catch(Exception $e){return -1;}finally{global $fin;$fin++;}}
function nothing($x){}
function emp($x,$y){}
function keep($o,$k=1){return $o;}
function push($a,$v=1){$a[]=$v;return $a;}
function globl($x){global $g;$g+=$x;return $g;}
function stati($x){static $n=0;$n+=$x;return $n;}
function low($x,$y="A"){return strtolower($y).$x;}
#[Deprecated("old")] function dep($x){return $x;}
#[NoDiscard("use it")] function nod($x){return $x;}
function strict_ret($x):int{return $x;}
function cb($f,$x){return $f($x);}
function objs(D $d,int $n=1){return $d->n+$n;}
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){global $log;$log[]=$this->n;}}
