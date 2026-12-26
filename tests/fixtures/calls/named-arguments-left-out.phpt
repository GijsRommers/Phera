--TEST--
What a function sees of the arguments that named ones leave out
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function f($a=1,$b=2,$c=3){return [func_get_args(),func_num_args()];} for($i=0;$i<3;$i++){
show(fn()=>f(b:9));
show(fn()=>f(c:9));
show(fn()=>f(c:9,a:8));
show(fn()=>f(a:8));
show(fn()=>f(b:7,a:8));
show(fn()=>f(c:6,b:7,a:8)); } function v($a,...$r){return [$a,$r];} show(fn()=>v(a:1));
show(fn()=>v(1,x:2));
show(fn()=>v(x:2,a:3));
function r(&$a,$b){$a.=$b;} $z='q'; r(b:'w',a:$z); echo $z,"\n"; function &rr($a){static $s=0; $s+=$a; return $s;} $k=&rr(a:3); $k=10; echo rr(a:1),"\n";
--EXPECT--
[[1,9],2]
[[1,2,9],3]
[[8,2,9],3]
[[8],1]
[[8,7],2]
[[8,7,6],3]
[[1,9],2]
[[1,2,9],3]
[[8,2,9],3]
[[8],1]
[[8,7],2]
[[8,7,6],3]
[[1,9],2]
[[1,2,9],3]
[[8,2,9],3]
[[8],1]
[[8,7],2]
[[8,7,6],3]
[1,[]]
[1,{"x":2}]
[3,{"x":2}]
qw
11
