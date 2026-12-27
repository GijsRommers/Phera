--TEST--
A small setter with a union type gets every kind of value
--FILE--
<?php 
class C{public int|string|null $p=1;function m(int|string|null $a){$this->p=$a;return null;}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;for($i=0;$i<$n;$i++){$r=$o->m($a);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
--EXPECTF--
0 NULL:NULL | C1
1 NULL:NULL | C2
2 NULL:NULL | C0
3 NULL:NULL | C-7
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
NULL:NULL | C1
5 NULL:NULL | C0
6 NULL:NULL | C'NAN'
7 NULL:NULL | C'INF'
8 NULL:NULL | C'3'
9 NULL:NULL | C'3.5'
10 NULL:NULL | C'abc'
11 NULL:NULL | C''
12 NULL:NULL | C
13 NULL:NULL | C1
14 NULL:NULL | C0
15 NULL:NULL | C9223372036854775807
16 NULL:NULL | C-9223372036854775807-1
17 17 TypeError: C::m(): Argument #1 ($a) must be of type string|int|null, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C1
18 18 TypeError: C::m(): Argument #1 ($a) must be of type string|int|null, array given, called in %s on line 5 @2 #0 %s(5): C->m(Array)
#1 %s(8): t(Object(C), Array, 1200)
#2 {main} | C1
19 19 TypeError: C::m(): Argument #1 ($a) must be of type string|int|null, C given, called in %s on line 5 @2 #0 %s(5): C->m(Object(C))
#1 %s(8): t(Object(C), Object(C), 1200)
#2 {main} | C1
20 20 TypeError: C::m(): Argument #1 ($a) must be of type string|int|null, Z given, called in %s on line 5 @2 #0 %s(5): C->m(Object(Z))
#1 %s(8): t(Object(C), Object(Z), 1200)
#2 {main} | C1
21 NULL:NULL | C'7'
22 NULL:NULL | C65
~Z
