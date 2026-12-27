<?php declare(strict_types=1);
class C{public int $p=1;function m($a):int{return $this->p+=$a;}}
class Z{function __destruct(){echo "~Z\n";}}
class T{function __toString(){return "7";}}
function t($o,$a,$n){$r=null;$w=1;for($i=0;$i<$n;$i++){if($i===$n-2){$w=$a;}$r=$o->m($w);}return $r;}
function show($v){if(is_object($v))return get_class($v).(isset($v->p)&&!is_object($v->p)?var_export($v->p,true):"");return is_array($v)?"[".implode(",",array_map("show",$v))."]":gettype($v).":".var_export($v,true);}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<40)echo "E$n $m @$l\n";return true;});
foreach([1,2,0,-7,1.5,-0.0,NAN,INF,"3","3.5","abc","",null,true,false,PHP_INT_MAX,PHP_INT_MIN,[],[1],new C,new Z,new T,65] as $k=>$a){$o=new C;try{t($o,1,1500);echo $k," ",show(t($o,$a,1200));}catch(Throwable $e){echo $k," ",get_class($e),": ",$e->getMessage()," @",$e->getLine()," ",str_replace(__DIR__,"",$e->getTraceAsString());}echo " | ",show($o),"\n";}
