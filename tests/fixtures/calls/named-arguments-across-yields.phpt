--TEST--
A generator that suspends between named arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function add($a,$b){return "($a+$b)";} function g(){ $r=add(b:yield 1,a:yield 2); echo "$r\n"; $r=str_pad(length:yield 3,string:yield 4,pad_type:yield 5); echo "$r|\n"; $r=json_decode(yield 6,flags:JSON_OBJECT_AS_ARRAY); echo json_encode($r),"\n"; $r=number_format(yield 7,thousands_separator:yield 8); echo $r,"\n"; } $g=g(); foreach([10,20,8,'ab',STR_PAD_LEFT,'{"z":1}',9999999,'_'] as $v){ echo $g->current(),':'; $g->send($v);} var_dump($g->valid());
--EXPECT--
1:2:(20+10)
3:4:5:      ab|
6:{"z":1}
7:8:9_999_999
bool(false)
