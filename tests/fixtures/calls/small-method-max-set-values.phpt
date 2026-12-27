--TEST--
A small method with a branch gets every kind of value after many rounds
--FILE--
<?php 
class C{public $p=3;function m($a){if($a>$this->p){$this->p=$a;}return $this;}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;$w=1;for($i=0;$i<$n;$i++){if($i===$n-2){$w=$a;}$r=$o->m($w);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
--EXPECT--
0 C3 | C3
1 C3 | C3
2 C3 | C3
3 C3 | C3
4 C3 | C3
5 C3 | C3
6 C3 | C3
7 CINF | CINF
8 C3 | C3
9 C'3.5' | C'3.5'
10 C'abc' | C'abc'
11 C3 | C3
12 C3 | C3
13 C3 | C3
14 C3 | C3
15 C9223372036854775807 | C9223372036854775807
16 C3 | C3
17 Carray (
) | Carray (
)
18 Carray (
  0 => 1,
) | Carray (
  0 => 1,
)
19 E8 Object of class C could not be converted to int @2
E8 Object of class C could not be converted to int @2
C3 | C3
20 E8 Object of class Z could not be converted to int @2
E8 Object of class Z could not be converted to int @2
C3 | C3
21 E8 Object of class T could not be converted to int @2
E8 Object of class T could not be converted to int @2
C3 | C3
22 C65 | C65
~Z
