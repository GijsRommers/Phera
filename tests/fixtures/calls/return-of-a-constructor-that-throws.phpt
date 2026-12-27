--TEST--
A constructor that throws, and one whose variable throws when it goes
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
class K{public $d;function __construct($i){$this->d=new D("t$i"); if($i%2) throw new Exception("no$i");}}
for($i=0;$i<6;$i++){tryit(function()use($i){return new K($i);});}
$x=null; echo "|\n";
--EXPECT--
K ~t0 ~t1 Exception: no1@6 K ~t2 ~t3 Exception: no3@6 K ~t4 ~t5 Exception: no5@6 |
