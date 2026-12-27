--TEST--
What a constructor returns is thrown away and its variables go in PHP's order
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
class K0{public $p;function __construct($i){$this->p=$i; $q=new D("r$i"); return $q;}}
for($i=0;$i<4;$i++){$x=new K0($i);say($x->p);}
$x=null; echo "|\n";
class K1{function __construct($i){ if($i>38) return $nope; }}
set_error_handler(function($n,$m){echo "[$m] ";}); for($i=0;$i<40;$i++){$x=new K1($i);}
say($x);
$x=null; echo "|\n";
class K2{public $d;function __construct($i){$this->d=new D("k$i");}}
function f2(){for($i=0;$i<4;$i++){$x=new K2($i);echo "[$i] ";}
echo "end ";}
f2(); f2();
$x=null; echo "|\n";
class K3{function __construct($i){$a=new D("a$i");$b=new D("b$i");$c=[$a,new D("c$i")];}}
for($i=0;$i<4;$i++){$x=new K3($i);echo "[$i] ";}
$x=null; echo "|\n";
--EXPECT--
~r0 0 ~r1 1 ~r2 2 ~r3 3 |
[Undefined variable $nope] K1 |
[0] ~k0 [1] ~k1 [2] ~k2 [3] end ~k3 [0] ~k0 [1] ~k1 [2] ~k2 [3] end ~k3 |
~b0 ~a0 ~c0 [0] ~b1 ~a1 ~c1 [1] ~b2 ~a2 ~c2 [2] ~b3 ~a3 ~c3 [3] |
