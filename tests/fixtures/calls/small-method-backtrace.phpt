--TEST--
Backtraces of errors in small methods
--FILE--
<?php
class A{public $k=1;function f(string $v){$this->k=$v;}function g(int $v){return $this->k+$v;}}class S{function __toString(){$t=debug_backtrace();return count($t).$t[0]["function"];}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$o->f(new S);$r=$o->k;$o->k=$i;if($i>2997)$s+=$o->g("7");if($i==2999)$o->g("no");}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(0)
  [1]=>
  string(11) "5__toString"
  [2]=>
  NULL
}
TypeError:A::g(): Argument #1 ($v) must be of type int, string given, called in %s on line 4@2
#0 %s(4): A->g('no')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
TypeError:A::g(): Argument #1 ($v) must be of type int, string given, called in %s on line 4@2
#0 %s(4): A->g('no')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
