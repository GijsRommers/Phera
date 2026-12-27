--TEST--
A returned object and the variables that go beside it
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
class R{function m($i):D{$q=new D("q$i");return new D("r$i");}
function n($i):?D{$a=new D("a$i");return $a;}}
$r=new R; for($i=0;$i<3;$i++){$x=$r->m($i);echo "| ";$x=$r->n($i);echo "[$i] ";}
$r->m(8); echo "| "; $r->n(9); echo "end ";
$x=null; echo "|\n";
--EXPECT--
~q0 | ~r0 [0] ~q1 ~a0 | ~r1 [1] ~q2 ~a1 | ~r2 [2] ~r8 ~q8 | ~a9 end ~a2 |
