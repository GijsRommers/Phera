--TEST--
A small method in a strict file gets every kind of value
--FILE--
<?php declare(strict_types=1);
class C{public int $p=5;function m(int $a){return $this->p+$a;}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;$w=1;for($i=0;$i<$n;$i++){if($i===$n-2){$w=$a;}$r=$o->m($w);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
--EXPECTF--
0 integer:6 | C5
1 integer:7 | C5
2 integer:5 | C5
3 integer:-2 | C5
4 4 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(1.5)
#1 %s(8): t(Object(C), 1.5, 1200)
#2 {main} | C5
5 5 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(-0.0)
#1 %s(8): t(Object(C), -0.0, 1200)
#2 {main} | C5
6 6 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(NAN)
#1 %s(8): t(Object(C), NAN, 1200)
#2 {main} | C5
7 7 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(INF)
#1 %s(8): t(Object(C), INF, 1200)
#2 {main} | C5
8 8 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('3')
#1 %s(8): t(Object(C), '3', 1200)
#2 {main} | C5
9 9 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('3.5')
#1 %s(8): t(Object(C), '3.5', 1200)
#2 {main} | C5
10 10 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('abc')
#1 %s(8): t(Object(C), 'abc', 1200)
#2 {main} | C5
11 11 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('')
#1 %s(8): t(Object(C), '', 1200)
#2 {main} | C5
12 12 TypeError: C::m(): Argument #1 ($a) must be of type int, null given, called in %s on line 5 @2 #0 %s(5): C->m(NULL)
#1 %s(8): t(Object(C), NULL, 1200)
#2 {main} | C5
13 13 TypeError: C::m(): Argument #1 ($a) must be of type int, true given, called in %s on line 5 @2 #0 %s(5): C->m(true)
#1 %s(8): t(Object(C), true, 1200)
#2 {main} | C5
14 14 TypeError: C::m(): Argument #1 ($a) must be of type int, false given, called in %s on line 5 @2 #0 %s(5): C->m(false)
#1 %s(8): t(Object(C), false, 1200)
#2 {main} | C5
15 double:9.223372036854776E+18 | C5
16 integer:-9223372036854775803 | C5
17 17 TypeError: C::m(): Argument #1 ($a) must be of type int, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C5
18 18 TypeError: C::m(): Argument #1 ($a) must be of type int, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C5
19 19 TypeError: C::m(): Argument #1 ($a) must be of type int, C given, called in %s on line 5 @2 #0 %s(5): C->m(Object(C))
#1 %s(8): t(Object(C), Object(C), 1200)
#2 {main} | C5
20 20 TypeError: C::m(): Argument #1 ($a) must be of type int, Z given, called in %s on line 5 @2 #0 %s(5): C->m(Object(Z))
#1 %s(8): t(Object(C), Object(Z), 1200)
#2 {main} | C5
21 21 TypeError: C::m(): Argument #1 ($a) must be of type int, T given, called in %s on line 5 @2 #0 %s(5): C->m(Object(T))
#1 %s(8): t(Object(C), Object(T), 1200)
#2 {main} | C5
22 integer:70 | C5
~Z
