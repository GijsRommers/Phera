--TEST--
A namespace has functions of the same names with other parameters
--FILE--
<?php
namespace App\W;
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
if (true) {
function str_pad($string,$length,$pad_type='mine'){return "own:$string:$length:$pad_type";} function trim($characters,$string='S'){return "own:$string:$characters";} } for($i=0;$i<3;$i++){
show(fn()=>str_pad('a',4,pad_type:STR_PAD_LEFT));
show(fn()=>trim(characters:'q',string:'z'));
show(fn()=>trim(characters:'q'));
show(fn()=>\trim(characters:'q',string:'qzq')); }
--EXPECT--
"own:a:4:0"
"own:z:q"
"own:S:q"
"z"
"own:a:4:0"
"own:z:q"
"own:S:q"
"z"
"own:a:4:0"
"own:z:q"
"own:S:q"
"z"
