--TEST--
Traces and exceptions out of closures that a running loop calls
--FILE--
<?php
// trace in closure
class t_traceclosure{function mk(){return function($a,$b=2){return count(debug_backtrace()).json_encode(array_map(fn($f)=>array_diff_key($f,['file'=>1,'object'=>1,'args'=>1])+['n'=>count($f['args']??[])],debug_backtrace())); }; }}
$f=(new t_traceclosure)->mk();$g=static function($a)use($f){$r=$f($a);return $r; };function go_traceclosure($h){$s='';for($i=0;$i<30;$i++){$s=$h($i); }return $s; }
foreach([$g,$f] as $c)echo preg_replace('~\\\\/\S*?\.php~','',go_traceclosure($c)),"\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// exception trace
class t_exceptiontrace{private $q=1;function mk(){return function($a){$x=$a+$this->q;if($a==25)throw new LogicException("at $a");return $x; }; }}
function go_exceptiontrace($f){$s=0;for($i=0;$i<30;$i++){$s+=$f($i); }return $s; }
try{go_exceptiontrace((new t_exceptiontrace)->mk()); }catch(LogicException $e){echo $e->getMessage(),$e->getLine(),"\n",preg_replace('~/\S*\.php~','',$e->getTraceAsString()),"\n"; }
$f=function($a)use(&$f){if($a==0)throw new Exception("deep");return $f($a-1); };
try{for($i=0;$i<9;$i++){$f($i==8?0:$i+0); }}catch(Exception $e){echo $e->getMessage(),count($e->getTrace()),"\n"; }
try{for($i=5;$i<9;$i++){$f($i); }}catch(Exception $e){echo $e->getMessage(),count($e->getTrace()),"\n";foreach($e->getTrace() as $t)echo $t['function'],json_encode($t['args']??null),$t['line'],"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// func info
$f=function(){return [__FUNCTION__,__METHOD__,__CLASS__,func_get_args()]; };for($i=0;$i<5;$i++){$r=$f($i,1); }echo json_encode(str_replace(__FILE__,'',$r)),"\n";class Fi{function mk(){return fn()=>[__FUNCTION__,__METHOD__,__CLASS__,func_get_args()]; }}$g=(new Fi)->mk();for($i=0;$i<5;$i++){$r=$g($i,1); }echo json_encode($r),"\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECTF--
3[{"line":4,"function":"{closure:t_traceclosure::mk():3}","class":"t_traceclosure","type":"->","n":1},{"line":4,"function":"{closure::4}","n":1},{"line":5,"function":"go_traceclosure","n":1}]
2[{"line":4,"function":"{closure:t_traceclosure::mk():3}","class":"t_traceclosure","type":"->","n":1},{"line":5,"function":"go_traceclosure","n":1}]
at 258
#0 (9): t_exceptiontrace->{closure:t_exceptiontrace::mk():8}(25)
#1 (10): go_exceptiontrace(Object(Closure))
#2 {main}
deep1
deep6
{closure:%s:11}[0]11
{closure:%s:11}[1]11
{closure:%s:11}[2]11
{closure:%s:11}[3]11
{closure:%s:11}[4]11
{closure:%s:11}[5]13

Warning: Array to string conversion in %s on line 16
["{closure::16}","{closure::16}","","Array"]
["{closure:Fi::mk():16}","{closure:Fi::mk():16}","Fi",[4,1]]
