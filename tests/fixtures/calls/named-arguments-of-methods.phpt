--TEST--
Named arguments of methods and constructors
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
class A{
function m($a,$b=2,$c=3){return [$a,$b,$c,$this::class];}static function s($a,$b=2,$c=3){return [$a,$b,$c,static::class];}private function p($a,$b=1){return [$a,$b];}function q(){return $this->p(b:5,a:6);}}class B extends A{
function m($x,$b=9,$c=8){return ["B",$x,$b,$c];}}
all(function(){$o=new A;$p=new B;echo json_encode([$o->m(a:1),$o->m(1,c:4),A::s(c:1,a:2),B::s(b:1,a:2),$p->m(x:1,c:2),$o->q()]),"\n";});
all(fn()=>(new B)->m(a:1));
all(function(){foreach([new A,new B,new A] as $o)echo json_encode($o->m(1,c:4)),"\n";});
--EXPECT--
[[1,2,3,"A"],[1,2,4,"A"],[2,2,1,"A"],[2,1,3,"B"],["B",1,9,2],[6,5]]
-- 200
Error: Unknown named parameter $a @10
#0 FILE(3): {closure:FILE:10}(7)
#1 FILE(10): all(Object(Closure))
#2 {main}
-- 200
[1,2,4,"A"]
["B",1,9,4]
[1,2,4,"A"]
-- 200
