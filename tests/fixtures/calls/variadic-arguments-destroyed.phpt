--TEST--
When variadic arguments are released
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
function v(...$a){echo "in ";}function w($x,...$a){$a=null;echo "in ";}function p(...$a){array_pop($a);echo "in ";return $a;}
all(function(){v(new D(1),new D(2));echo "|";w(new D(3),new D(4));echo "|";$r=p(new D(5),new D(6));echo "|";$r=null;echo "\n";});
--EXPECT--
in ~1 ~2 |in ~3 ~4 |in ~6 |~5 
-- 200
