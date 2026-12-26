--TEST--
Named arguments of unqualified calls in a namespace
--FILE--
<?php
namespace App\Q;
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function add($a,$b){return "($a+$b)";} for($i=0;$i<3;$i++){
show(fn()=>in_array(1,[1],strict:true));
show(fn()=>str_replace(subject:'aa',search:'a',replace:'b'));
show(fn()=>json_decode('{"a":1}',flags:JSON_OBJECT_AS_ARRAY));
show(fn()=>\str_pad('a',4,pad_type:STR_PAD_LEFT));
show(fn()=>add(b:1,a:2));
show(fn()=>\App\Q\add(b:1,a:2));
show(fn()=>namespace\add(b:1,a:2));
show(fn()=>strlen(string:'abc'));
show(fn()=>is_null(value:null));
show(fn()=>count(value:[1,2]));
show(fn()=>nope(a:1));
show(fn()=>strlen(x:1)); }
--EXPECT--
true
"bb"
{"a":1}
"   a"
"(2+1)"
"(2+1)"
"(2+1)"
3
true
2
Error: Call to undefined function App\Q\nope() @16
  {closure:FILE:16}([])
  App\Q\show([{}])
Error: Unknown named parameter $x @17
  {closure:FILE:17}([])
  App\Q\show([{}])
true
"bb"
{"a":1}
"   a"
"(2+1)"
"(2+1)"
"(2+1)"
3
true
2
Error: Call to undefined function App\Q\nope() @16
  {closure:FILE:16}([])
  App\Q\show([{}])
Error: Unknown named parameter $x @17
  {closure:FILE:17}([])
  App\Q\show([{}])
true
"bb"
{"a":1}
"   a"
"(2+1)"
"(2+1)"
"(2+1)"
3
true
2
Error: Call to undefined function App\Q\nope() @16
  {closure:FILE:16}([])
  App\Q\show([{}])
Error: Unknown named parameter $x @17
  {closure:FILE:17}([])
  App\Q\show([{}])
