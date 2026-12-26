--TEST--
Named arguments of a function of the same file: every order, and every mistake
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function s($x){echo "[$x]"; return $x;} function f($a,$b,$c=3){ return [func_get_args(),func_num_args(),$a,$b,$c]; } function t(int $a,string $b){ return [$a,$b]; } function two($a,$b){throw new Exception("t$a$b");}
for($i=0;$i<3;$i++){
show(fn()=>f(b:s(2),a:s(1)));
show(fn()=>f(c:s(9),b:s(2),a:s(1)));
show(fn()=>f(1,c:5,b:4));
show(fn()=>f(1,b:4));
show(fn()=>f(a:1));
show(fn()=>f(b:1));
show(fn()=>f(1,a:1));
show(fn()=>f(1,2,d:1));
show(fn()=>f(1,2,c:3,b:4));
show(fn()=>f(...[1],b:2));
show(fn()=>t(b:5,a:"7"));
show(fn()=>t(b:[],a:1));
show(fn()=>t(b:'x',a:'y'));
show(fn()=>two(b:1,a:2)); }
--EXPECT--
[2][1][[1,2],2,1,2,3]
[9][2][1][[1,2,9],3,1,2,9]
[[1,4,5],3,1,4,5]
[[1,4],2,1,4,3]
ArgumentCountError: Too few arguments to function f(), 1 passed in FILE on line 10 and at least 2 expected @4
  f([1])
  {closure:FILE:10}([])
  show([{}])
ArgumentCountError: f(): Argument #1 ($a) not passed @4
  f([null,1])
  {closure:FILE:11}([])
  show([{}])
Error: Named parameter $a overwrites previous argument @12
  {closure:FILE:12}([])
  show([{}])
Error: Unknown named parameter $d @13
  {closure:FILE:13}([])
  show([{}])
Error: Named parameter $b overwrites previous argument @14
  {closure:FILE:14}([])
  show([{}])
[[1,2],2,1,2,3]
[7,"5"]
TypeError: t(): Argument #2 ($b) must be of type string, array given, called in FILE on line 17 @4
  t([1,[]])
  {closure:FILE:17}([])
  show([{}])
TypeError: t(): Argument #1 ($a) must be of type int, string given, called in FILE on line 18 @4
  t(["y","x"])
  {closure:FILE:18}([])
  show([{}])
Exception: t21 @4
  two([2,1])
  {closure:FILE:19}([])
  show([{}])
[2][1][[1,2],2,1,2,3]
[9][2][1][[1,2,9],3,1,2,9]
[[1,4,5],3,1,4,5]
[[1,4],2,1,4,3]
ArgumentCountError: Too few arguments to function f(), 1 passed in FILE on line 10 and at least 2 expected @4
  f([1])
  {closure:FILE:10}([])
  show([{}])
ArgumentCountError: f(): Argument #1 ($a) not passed @4
  f([null,1])
  {closure:FILE:11}([])
  show([{}])
Error: Named parameter $a overwrites previous argument @12
  {closure:FILE:12}([])
  show([{}])
Error: Unknown named parameter $d @13
  {closure:FILE:13}([])
  show([{}])
Error: Named parameter $b overwrites previous argument @14
  {closure:FILE:14}([])
  show([{}])
[[1,2],2,1,2,3]
[7,"5"]
TypeError: t(): Argument #2 ($b) must be of type string, array given, called in FILE on line 17 @4
  t([1,[]])
  {closure:FILE:17}([])
  show([{}])
TypeError: t(): Argument #1 ($a) must be of type int, string given, called in FILE on line 18 @4
  t(["y","x"])
  {closure:FILE:18}([])
  show([{}])
Exception: t21 @4
  two([2,1])
  {closure:FILE:19}([])
  show([{}])
[2][1][[1,2],2,1,2,3]
[9][2][1][[1,2,9],3,1,2,9]
[[1,4,5],3,1,4,5]
[[1,4],2,1,4,3]
ArgumentCountError: Too few arguments to function f(), 1 passed in FILE on line 10 and at least 2 expected @4
  f([1])
  {closure:FILE:10}([])
  show([{}])
ArgumentCountError: f(): Argument #1 ($a) not passed @4
  f([null,1])
  {closure:FILE:11}([])
  show([{}])
Error: Named parameter $a overwrites previous argument @12
  {closure:FILE:12}([])
  show([{}])
Error: Unknown named parameter $d @13
  {closure:FILE:13}([])
  show([{}])
Error: Named parameter $b overwrites previous argument @14
  {closure:FILE:14}([])
  show([{}])
[[1,2],2,1,2,3]
[7,"5"]
TypeError: t(): Argument #2 ($b) must be of type string, array given, called in FILE on line 17 @4
  t([1,[]])
  {closure:FILE:17}([])
  show([{}])
TypeError: t(): Argument #1 ($a) must be of type int, string given, called in FILE on line 18 @4
  t(["y","x"])
  {closure:FILE:18}([])
  show([{}])
Exception: t21 @4
  two([2,1])
  {closure:FILE:19}([])
  show([{}])
