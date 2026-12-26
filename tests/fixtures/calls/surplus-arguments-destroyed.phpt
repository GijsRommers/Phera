--TEST--
When surplus arguments are released
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
function l($a){return 1;}function n($a){$x=1;echo "in ";return $x;}
all(function(){l(1,new D("a"),new D("b"));echo "|";n(1,new D("a"),new D("b"));echo "|";l(new D("c"),new D("d"));echo "|\n";$d=new D("k");l(1,$d);unset($d);echo "\n";});
--EXPECT--
~a ~b |in ~a ~b |~c ~d |
~k 
-- 200
