--TEST--
A small method adds every kind of value to a property
--FILE--
<?php 
class C{public $p=1;function m($a):void{$this->p+=$a;}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;$w=1;for($i=0;$i<$n;$i++){if($i===$n-2){$w=$a;}$r=$o->m($w);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
--EXPECTF--
0 NULL:NULL | C2701
1 NULL:NULL | C2703
2 NULL:NULL | C2699
3 NULL:NULL | C2685
4 NULL:NULL | C2702.0
5 NULL:NULL | C2699.0
6 NULL:NULL | CNAN
7 NULL:NULL | CINF
8 NULL:NULL | C2705
9 NULL:NULL | C2706.0
10 10 TypeError: Unsupported operand types: int + string @2 #0 %s(5): C->m('abc')
#1 %s(8): t(Object(C), 'abc', 1200)
#2 {main} | C2699
11 11 TypeError: Unsupported operand types: int + string @2 #0 %s(5): C->m('')
#1 %s(8): t(Object(C), '', 1200)
#2 {main} | C2699
12 NULL:NULL | C2699
13 NULL:NULL | C2701
14 NULL:NULL | C2699
15 NULL:NULL | C1.8446744073709552E+19
16 NULL:NULL | C-1.8446744073709548E+19
17 17 TypeError: Unsupported operand types: int + array @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C2699
18 18 TypeError: Unsupported operand types: int + array @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C2699
19 19 TypeError: Unsupported operand types: int + C @2 #0 %s(5): C->m(Object(C))
#1 %s(8): t(Object(C), Object(C), 1200)
#2 {main} | C2699
20 20 TypeError: Unsupported operand types: int + Z @2 #0 %s(5): C->m(Object(Z))
#1 %s(8): t(Object(C), Object(Z), 1200)
#2 {main} | C2699
21 21 TypeError: Unsupported operand types: int + T @2 #0 %s(5): C->m(Object(T))
#1 %s(8): t(Object(C), Object(T), 1200)
#2 {main} | C2699
22 NULL:NULL | C2829
~Z
