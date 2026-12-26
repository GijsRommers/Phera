--TEST--
Named arguments for parameters that take a reference
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function m(){ $r=preg_match('/(b)(c)?/','abc',flags:PREG_OFFSET_CAPTURE,matches:$m); return [$r,$m]; } show('m');
function m2(){ preg_match(subject:'xay',matches:$m,pattern:'/a/'); return $m; } show('m2');
function m3(){ $a=[3,1,2]; sort(array:$a,flags:SORT_STRING); usort(callback:fn($x,$y)=>$y<=>$x,array:$a); return $a; } show('m3');
function m4(){ $a=['k'=>[3,1]]; sort(array:$a['k']); return $a; } show('m4');
function m5(){ str_replace('a','b','aaa',count:$c); return $c; } show('m5');
function m6(){ $o=new stdClass; $o->p=null; preg_match('/a/','a',matches:$o->p); return $o; } show('m6');
function m7(){ preg_match_all('/a/','aXa',$m,offset:1); return $m; } show('m7');
function m8(){ preg_match_all('/a/','aXa',flags:PREG_SET_ORDER); return 1; } show('m8');
function m9(){ return preg_match('/a/','aXa',offset:3);} show('m9');
--EXPECT--
[1,[["bc",1],["b",1],["c",2]]]
["a"]
[3,2,1]
{"k":[1,3]}
3
{"p":["a"]}
[["a"]]
1
0
