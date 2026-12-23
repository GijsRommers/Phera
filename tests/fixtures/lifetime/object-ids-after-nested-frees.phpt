--TEST--
An object gives its id back after the objects it holds
--FILE--
<?php
// An object gives its number back after everything it holds, so the next
// objects take the numbers in the order PHP hands them out.
class N { public $next; public $v; function __construct($v,$n){$this->v=$v;$this->next=$n;} }
function chain($k){ $h=null; for($i=0;$i<$k;$i++) $h=new N($i,$h); return $h; }
$h=chain(5); $ids=[]; for($p=$h;$p;$p=$p->next) $ids[]=spl_object_id($p); unset($p); echo implode(',',$ids),"\n";
$h=null; $n=[]; for($i=0;$i<7;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; unset($o);$n=null;
$n=[]; for($i=0;$i<7;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; unset($o);
class T { public $l; public $r; public $x=[]; }
function tree($d){ $t=new T; if($d){$t->l=tree($d-1);$t->r=tree($d-1);$t->x=[new T,'k'=>new T,[new T]];} return $t; }
$t=tree(3); $t=null; $n=[]; for($i=0;$i<40;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; unset($o);
$n=null; $s=new stdClass; $s->a=new stdClass; $s->a->b=new stdClass; $s->a->b->c=[new T]; $s->z=new T; unset($s); $n=[]; for($i=0;$i<8;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; 
unset($o); $n=null; $f=function() use(&$f){}; $q=new T; $q->l=$q; $q=null; $f=null; gc_collect_cycles(); $n=[]; for($i=0;$i<8;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; 
class D { public $a; public $b; public $n; function __construct($n,$a=null,$b=null){$this->n=$n;$this->a=$a;$this->b=$b;} function __destruct(){ echo "d{$this->n}#",spl_object_id($this)," "; } }
#[AllowDynamicProperties] class P { public $a; public $b; function __construct($a=null,$b=null){$this->a=$a;$this->b=$b;} }
function ids($k){ $n=[]; for($i=0;$i<$k;$i++){ $n[]=$o=new stdClass; echo spl_object_id($o),' '; } echo "\n"; }
$x=new D(1,new D(2,new P(new D(3))),new P(new P,new D(4))); $x=null; echo "\n"; ids(10);
$x=new P(new D(2,new P(new D(3))),new P(new P,new D(4))); $x=null; echo "\n"; ids(10);
$x=[new P(new P),new P(new P,new P)]; $x=null; ids(10);
$x=new ArrayObject([new P(new P),new P]); $x=null; ids(10);
$x=new SplObjectStorage; $x[new P(new P)]=new P; $x=null; ids(10);
$x=fn()=>1; $y=new P(new P); $z=function() use($y){}; $y=null; $z=null; ids(10);
function g(){ $a=new P(new P); $b=new P(new P); $c=new P; yield $a; yield $b; } 
$g=g(); $g->current(); $g->next(); $g=null; ids(10);
function loc(){ $a=new P(new P); $b=new P(new P(new P)); $c=[$a,$b]; } loc(); ids(10);
$x=new P(); $x->dyn=new P(new P); $x->dyn2=new P; $x=null; ids(10);
$x=new P(new P); $r=&$x->a; unset($r); $x=null; ids(10);
$e=new Exception('a',1,new Exception('b')); $e=null; ids(6);
$x=new SplObjectStorage; $w=WeakReference::create($x); $m=new WeakMap; $m[$x]=new P(new P); $x=null; ids(8);
$y=new P(new P); $z=function() use($y){}; $y=null; $z=null; ids(6);
$x=new P(new D('a',new P(new D('b'))), new D('c')); $x=null; ids(8);
$x=[new P(new P), 'k'=>[new P, [new P(new P)]]]; $x=null; ids(8);
$x=[1=>new P(new P), new P, new P]; unset($x[1]); ids(3); array_pop($x); ids(5); $x=[]; ids(8);
$x=new P(new P); $x->a=null; ids(4); $x->a=new P(new P(new P)); $x->a=5; ids(6);
$x=[new P(new P(new P)), new P]; [$a,$b]=$x; $x=null; $a=null; ids(6); $b=null; ids(6);
function r() { return new P(new P(new P)); } r(); ids(4); r()->a; ids(4); $z=r()->a; ids(5);
?>
--EXPECT--
5,4,3,2,1
5 4 3 2 1 6 7 
7 6 1 2 3 4 5 
5 4 3 2 1 6 7 8 43 42 41 25 40 39 38 32 37 36 35 34 33 26 31 30 29 28 27 9 24 23 22 16 21 20 19 18 17 10 15 14 
14 18 15 10 17 19 20 21 
20 21 19 17 10 15 18 14 
d1#16 d2#22 d3#24 d4#28 
16 9 28 27 22 23 24 29 30 31 
d2#30 d3#24 d4#27 
31 23 27 22 30 29 24 28 9 16 
28 29 24 16 9 30 22 27 23 31 
31 22 23 27 30 9 16 24 29 28 
28 16 29 24 9 30 27 23 22 31 
27 22 23 30 9 24 29 16 28 26 
26 29 24 9 28 16 30 23 22 27 
23 30 16 27 22 28 9 24 29 26 
26 24 31 29 9 28 22 27 16 30 
30 16 27 22 28 9 29 31 24 26 
26 24 31 29 9 28 
28 31 24 26 22 27 16 30 
27 30 16 22 26 24 
da#26 db#16 dc#30 24 30 26 22 16 27 31 28 
16 22 27 28 31 26 30 24 
24 30 28 
31 28 30 24 27 
26 27 24 30 28 31 22 16 
22 31 28 30 
30 28 31 22 24 27 
27 24 22 16 28 30 
31 30 28 16 22 24 
24 22 16 28 
16 22 28 24 
24 16 30 31 27
