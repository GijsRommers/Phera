--TEST--
Named arguments of built-in functions, with parameters left out
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
show(fn()=>json_decode('{"a":1}',flags:JSON_OBJECT_AS_ARRAY));
show(fn()=>json_decode('{bad',flags:JSON_THROW_ON_ERROR));
show(fn()=>str_pad("a",5,pad_type:STR_PAD_LEFT));
show(fn()=>number_format(1234567.891,thousands_separator:' '));
show(fn()=>number_format(1234.5,2,thousands_separator:''));
show(fn()=>htmlspecialchars("<a> &amp;",double_encode:false));
show(fn()=>explode(',','a,b,c',limit:2));
show(fn()=>array_slice([1,2,3,'k'=>4],1,preserve_keys:true));
show(fn()=>array_slice([5=>1,2,3],offset:1,preserve_keys:true));
show(fn()=>round(5.055,mode:PHP_ROUND_HALF_EVEN));
show(fn()=>json_encode("é",depth:3));
show(fn()=>array_unique([1,"1",2],flags:SORT_REGULAR));
show(fn()=>mb_substr("héllo",1,encoding:"UTF-8"));
show(fn()=>var_export([1],return:true));
show(fn()=>print_r([1],return:true));
show(fn()=>trim("  x "));
show(fn()=>trim(string:"xax",characters:"x"));
show(fn()=>array_filter([1,0,2],mode:ARRAY_FILTER_USE_KEY));
show(fn()=>array_filter([1,2,3],mode:ARRAY_FILTER_USE_KEY,callback:fn($k)=>$k>0));
show(fn()=>iterator_to_array(new ArrayIterator(['a'=>1]),preserve_keys:false));
show(fn()=>array_keys([1,2,1],strict:true));
show(fn()=>range(1,10,step:3));
show(fn()=>str_split("abcdef",length:4));
show(fn()=>wordwrap("a long word here",cut_long_words:true));
show(fn()=>strpos("abcabc","b",offset:2));
show(fn()=>dirname(path:"/a/b/c",levels:2));
show(fn()=>intdiv(num2:2,num1:9));
show(fn()=>microtime(as_float:true)>1);
--EXPECT--
{"a":1}
JsonException: Syntax error @5
  json_decode(["{bad",null,512,4194304])
  {closure:FILE:5}([])
  show([{}])
"    a"
"1 234 568"
"1234.50"
"&lt;a&gt; &amp;"
["a","b,c"]
{"1":2,"2":3,"k":4}
{"6":2,"7":3}
5
"\"\\u00e9\""
{"0":1,"2":2}
"\u00e9llo"
"array (\n  0 => 1,\n)"
"Array\n(\n    [0] => 1\n)\n"
"x"
"a"
{"0":1,"2":2}
{"1":2,"2":3}
[1]
ArgumentCountError: array_keys(): Argument #2 ($filter_value) must be passed explicitly, because the default value is not known @24
  array_keys([[1,2,1],null,true])
  {closure:FILE:24}([])
  show([{}])
[1,4,7,10]
["abcd","ef"]
"a long word here"
4
"\/a"
4
true
