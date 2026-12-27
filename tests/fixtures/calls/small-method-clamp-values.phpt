--TEST--
A small method with nested conditions converts its argument
--FILE--
<?php 
class C{public int $p=3;function m(int $a):int{return $a<0?0:($a>$this->p?$this->p:$a);}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;for($i=0;$i<$n;$i++){$r=$o->m($a);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
--EXPECTF--
0 integer:1 | C3
1 integer:2 | C3
2 integer:0 | C3
3 integer:0 | C3
4 E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
E8192 Implicit conversion from float 1.5 to int loses precision @2
integer:1 | C3
5 integer:0 | C3
6 6 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(NAN)
#1 %s(8): t(Object(C), NAN, 1200)
#2 {main} | C3
7 7 TypeError: C::m(): Argument #1 ($a) must be of type int, float given, called in %s on line 5 @2 #0 %s(5): C->m(INF)
#1 %s(8): t(Object(C), INF, 1200)
#2 {main} | C3
8 integer:3 | C3
9 integer:3 | C3
10 10 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('abc')
#1 %s(8): t(Object(C), 'abc', 1200)
#2 {main} | C3
11 11 TypeError: C::m(): Argument #1 ($a) must be of type int, string given, called in %s on line 5 @2 #0 %s(5): C->m('')
#1 %s(8): t(Object(C), '', 1200)
#2 {main} | C3
12 12 TypeError: C::m(): Argument #1 ($a) must be of type int, null given, called in %s on line 5 @2 #0 %s(5): C->m(NULL)
#1 %s(8): t(Object(C), NULL, 1200)
#2 {main} | C3
13 integer:1 | C3
14 integer:0 | C3
15 integer:3 | C3
16 integer:0 | C3
17 17 TypeError: C::m(): Argument #1 ($a) must be of type int, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C3
18 18 TypeError: C::m(): Argument #1 ($a) must be of type int, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C3
19 19 TypeError: C::m(): Argument #1 ($a) must be of type int, C given, called in %s on line 5 @2 #0 %s(5): C->m(Object(C))
#1 %s(8): t(Object(C), Object(C), 1200)
#2 {main} | C3
20 20 TypeError: C::m(): Argument #1 ($a) must be of type int, Z given, called in %s on line 5 @2 #0 %s(5): C->m(Object(Z))
#1 %s(8): t(Object(C), Object(Z), 1200)
#2 {main} | C3
21 21 TypeError: C::m(): Argument #1 ($a) must be of type int, T given, called in %s on line 5 @2 #0 %s(5): C->m(Object(T))
#1 %s(8): t(Object(C), Object(T), 1200)
#2 {main} | C3
22 integer:3 | C3
~Z
