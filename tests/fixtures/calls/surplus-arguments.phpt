--TEST--
More arguments than parameters
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
function f($a){return func_get_args();}function g(){return func_num_args();}function l($a){return $a;}function h($a){$a=9;return func_get_args();}
all(function(){echo json_encode([f(1,2,3),g(1,2),l(1,2,3),h(1,2),g()]),"\n";});
--EXPECT--
[[1,2,3],2,1,[9,2],0]
-- 200
