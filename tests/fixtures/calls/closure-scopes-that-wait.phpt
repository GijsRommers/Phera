--TEST--
A closure body that waits in one class scope while it runs in another
--FILE--
<?php
// nested scopes live
class a_nestedlive{private $v=1; }class b_nestedlive{private $v=2; }
$f=function($o,$g,$d) {if($d==0)return 0;$x=$this->v*10;$y=$g($o,$g,$d-1);return $x+$y+$this->v; };
$a=new a_nestedlive;$b=new b_nestedlive;$fa=Closure::bind($f,$a,a_nestedlive::class);$fb=Closure::bind($f,$b,b_nestedlive::class);
$t=0;for($i=0;$i<60;$i++){$t+=$fa($b,$fb,3);$t+=$fb($a,$fa,2);$t+=$fa($a,$fa,2); }var_dump($t);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// dynamic new scope
class Pv{private function __construct(public int $n){}}$mk=Closure::bind(fn($n)=>new Pv($n),null,Pv::class);$s=0;for($i=0;$i<40;$i++){$s+=$mk($i)->n; }var_dump($s);$bad=fn($n)=>new Pv($n);try{for($i=0;$i<3;$i++)$bad($i); }catch(Error $e){echo $e->getMessage(),"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// fib ref
$fib=function($n)use(&$fib){return $n<2?$n:$fib($n-1)+$fib($n-2); };
$s=0;for($i=0;$i<16;$i++){$s+=$fib($i); }var_dump($s);$fib=null;var_dump($fib);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// recursion static fn
class Rc1{function go($n){$walk=function($t)use(&$walk){$s=$t['v'];for($i=0;$i<count($t['c']);$i++){$s+=$walk($t['c'][$i]); }return $s; };$t=['v'=>1,'c'=>[]];for($i=0;$i<$n;$i++){$t=['v'=>$i,'c'=>[$t,$t]]; }return $walk($t); }}var_dump((new Rc1)->go(8));
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// pass itself
$f=function($g,$n){if($n==0)return 1;return $n*$g($g,$n-1); };$s=0;for($i=0;$i<12;$i++){$s+=$f($f,$i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECT--
int(6600)
int(780)
Call to private Pv::__construct() from global scope
int(1596)
NULL
int(503)
int(43954714)
