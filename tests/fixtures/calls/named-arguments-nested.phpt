--TEST--
Calls with named arguments inside named arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function add($a,$b){return "($a+$b)";} show(fn()=>add(b:add(b:1,a:2),a:add(3,b:4)));
show(fn()=>add(b:str_pad(pad_type:STR_PAD_LEFT,length:4,string:'x'),a:str_replace(subject:add(b:'q',a:'z'),search:'q',replace:'w')));
show(fn()=>json_encode(flags:JSON_PRETTY_PRINT,value:json_decode('{"a":[1]}',flags:JSON_OBJECT_AS_ARRAY)));
show(fn()=>add(b:in_array(1,[1],strict:true)?'y':'n',a:null??'d')); $x=1;
show(function() use(&$x){ return add(b:$x++,a:$x); });
show(function() use(&$x){ return add(b:$x,a:$x+=5); });
--EXPECT--
"((3+4)+(2+1))"
"((z+w)+   x)"
"{\n    \"a\": [\n        1\n    ]\n}"
"(d+y)"
"(2+1)"
"(7+2)"
