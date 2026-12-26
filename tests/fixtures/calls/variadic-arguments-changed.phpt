--TEST--
A variadic parameter that the function changes
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
function v(...$a){$b=$a;$a[]=9;unset($a[0]);array_push($b,1);return [$a,$b,func_get_args()];}function u(...$a){unset($a);return func_get_args();}function sh(...$a){$x=array_shift($a);return [$x,$a];}
all(function(){echo json_encode([v(1,2),u(1,2),sh(1,2,3),sh()]),"\n";});
all(function(){$l=[1,2,3];$r=v(...$l);echo json_encode([$l,$r]),"\n";});
--EXPECT--
[[{"1":2,"2":9},[1,2,1],[1,2]],[1,2],[1,[2,3]],[null,[]]]
-- 200
[[1,2,3],[{"1":2,"2":3,"3":9},[1,2,3,1],[1,2,3]]]
-- 200
