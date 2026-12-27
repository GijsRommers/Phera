--TEST--
A return from catch and finally while the arguments of a call were evaluated
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
function f(...$a){return count($a);}
function t(){throw new Exception("e");}
function g($i){ $q=$i; try{ return f($i,f(1,t()),3); }catch(Exception $e){ return "c$i"; }
}
function h($i){ try{ return f($i,f(1,t()),3); }finally{ return "f$i"; }
}
function k($i){ foreach([1,2] as $x){ try{ f($x,t()); }catch(Exception $e){ continue; }finally{ if($x==2) return $x+$i; }
}
}
for($i=0;$i<30;$i++){$x=g($i);$y=h($i);$z=f($i,g($i),h($i),k($i));$w=k($i);}
say($x);say($y);say($z);say($w);
$x=null; echo "|\n";
--EXPECT--
"c29" "f29" 4 31 |
