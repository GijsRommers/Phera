--TEST--
A callback's name with colons is refused with PHP's message
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class A { static function m() { return 'm'; } function i() { return 'i'; } }
foreach (['::m', ':m', 'm:', 'A:m', 'A::', '::', ':', '', 'A::m', 'A::nope', 'B::m', ['A','::m'], ['A','::'], ['A',':m'], ['A','A::m'], ['A',''], ['','m'], ['', '::m'], [new A,'::m'], ['B','::m'], ['A'], ['A', 5], [5, 'm'], 5, null, new A, ['A','i'], ['x' => 'A', 'y' => 'm']] as $c) {
 foreach (['call_user_func', 'array_map', 'usort', 'is_callable', 'dyn', 'from'] as $how) {
  try {
   $l = [1, 2];
   echo json_encode($c), ' ', $how, ': ';
   $r = match ($how) { 'call_user_func' => call_user_func($c), 'array_map' => array_map($c, [1]), 'usort' => usort($l, $c), 'is_callable' => is_callable($c), 'dyn' => $c(), 'from' => Closure::fromCallable($c)() };
   echo json_encode($r), "\n";
  } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
 }
}
--EXPECT--
"::m" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
"::m" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
"::m" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, invalid function name
"::m" is_callable: false
"::m" dyn: Error Class "" not found
"::m" from: TypeError Failed to create closure from callable: invalid function name
":m" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, function ":m" not found or invalid function name
":m" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, function ":m" not found or invalid function name
":m" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, function ":m" not found or invalid function name
":m" is_callable: false
":m" dyn: Error Call to undefined function :m()
":m" from: TypeError Failed to create closure from callable: function ":m" not found or invalid function name
"m:" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, function "m:" not found or invalid function name
"m:" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, function "m:" not found or invalid function name
"m:" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, function "m:" not found or invalid function name
"m:" is_callable: false
"m:" dyn: Error Call to undefined function m:()
"m:" from: TypeError Failed to create closure from callable: function "m:" not found or invalid function name
"A:m" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, function "A:m" not found or invalid function name
"A:m" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, function "A:m" not found or invalid function name
"A:m" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, function "A:m" not found or invalid function name
"A:m" is_callable: false
"A:m" dyn: Error Call to undefined function A:m()
"A:m" from: TypeError Failed to create closure from callable: function "A:m" not found or invalid function name
"A::" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class A does not have a method ""
"A::" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class A does not have a method ""
"A::" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class A does not have a method ""
"A::" is_callable: false
"A::" dyn: Error Call to undefined method A::()
"A::" from: TypeError Failed to create closure from callable: class A does not have a method ""
"::" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
"::" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
"::" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, invalid function name
"::" is_callable: false
"::" dyn: Error Class "" not found
"::" from: TypeError Failed to create closure from callable: invalid function name
":" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, function ":" not found or invalid function name
":" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, function ":" not found or invalid function name
":" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, function ":" not found or invalid function name
":" is_callable: false
":" dyn: Error Call to undefined function :()
":" from: TypeError Failed to create closure from callable: function ":" not found or invalid function name
"" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, function "" not found or invalid function name
"" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, function "" not found or invalid function name
"" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, function "" not found or invalid function name
"" is_callable: false
"" dyn: Error Call to undefined function ()
"" from: TypeError Failed to create closure from callable: function "" not found or invalid function name
"A::m" call_user_func: "m"
"A::m" array_map: ["m"]
"A::m" usort: true
"A::m" is_callable: true
"A::m" dyn: "m"
"A::m" from: "m"
"A::nope" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class A does not have a method "nope"
"A::nope" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class A does not have a method "nope"
"A::nope" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class A does not have a method "nope"
"A::nope" is_callable: false
"A::nope" dyn: Error Call to undefined method A::nope()
"A::nope" from: TypeError Failed to create closure from callable: class A does not have a method "nope"
"B::m" call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "B" not found
"B::m" array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "B" not found
"B::m" usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class "B" not found
"B::m" is_callable: false
"B::m" dyn: Error Class "B" not found
"B::m" from: TypeError Failed to create closure from callable: class "B" not found
["A","::m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
["A","::m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
["A","::m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, invalid function name
["A","::m"] is_callable: false
["A","::m"] dyn: Error Call to undefined method A::::m()
["A","::m"] from: TypeError Failed to create closure from callable: invalid function name
["A","::"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
["A","::"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
["A","::"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, invalid function name
["A","::"] is_callable: false
["A","::"] dyn: Error Call to undefined method A::::()
["A","::"] from: TypeError Failed to create closure from callable: invalid function name
["A",":m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class A does not have a method ":m"
["A",":m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class A does not have a method ":m"
["A",":m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class A does not have a method ":m"
["A",":m"] is_callable: false
["A",":m"] dyn: Error Call to undefined method A:::m()
["A",":m"] from: TypeError Failed to create closure from callable: class A does not have a method ":m"
["A","A::m"] call_user_func: 
Deprecated: Callables of the form ["A", "A::m"] are deprecated in FILE on line 9
"m"
["A","A::m"] array_map: 
Deprecated: Callables of the form ["A", "A::m"] are deprecated in FILE on line 9
["m"]
["A","A::m"] usort: 
Deprecated: Callables of the form ["A", "A::m"] are deprecated in FILE on line 9
true
["A","A::m"] is_callable: 
Deprecated: Callables of the form ["A", "A::m"] are deprecated in FILE on line 9
true
["A","A::m"] dyn: Error Call to undefined method A::A::m()
["A","A::m"] from: 
Deprecated: Callables of the form ["A", "A::m"] are deprecated in FILE on line 9
"m"
["A",""] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class A does not have a method ""
["A",""] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class A does not have a method ""
["A",""] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class A does not have a method ""
["A",""] is_callable: false
["A",""] dyn: Error Call to undefined method A::()
["A",""] from: TypeError Failed to create closure from callable: class A does not have a method ""
["","m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "" not found
["","m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "" not found
["","m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class "" not found
["","m"] is_callable: false
["","m"] dyn: Error Class "" not found
["","m"] from: TypeError Failed to create closure from callable: class "" not found
["","::m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "" not found
["","::m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "" not found
["","::m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class "" not found
["","::m"] is_callable: false
["","::m"] dyn: Error Class "" not found
["","::m"] from: TypeError Failed to create closure from callable: class "" not found
[{},"::m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
[{},"::m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
[{},"::m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, invalid function name
[{},"::m"] is_callable: false
[{},"::m"] dyn: Error Call to undefined method A::::m()
[{},"::m"] from: TypeError Failed to create closure from callable: invalid function name
["B","::m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "B" not found
["B","::m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "B" not found
["B","::m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, class "B" not found
["B","::m"] is_callable: false
["B","::m"] dyn: Error Class "B" not found
["B","::m"] from: TypeError Failed to create closure from callable: class "B" not found
["A"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, array callback must have exactly two members
["A"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, array callback must have exactly two members
["A"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, array callback must have exactly two members
["A"] is_callable: false
["A"] dyn: Error Array callback must have exactly two elements
["A"] from: TypeError Failed to create closure from callable: array callback must have exactly two members
["A",5] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method
["A",5] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, second array member is not a valid method
["A",5] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, second array member is not a valid method
["A",5] is_callable: false
["A",5] dyn: Error Second array member is not a valid method
["A",5] from: TypeError Failed to create closure from callable: second array member is not a valid method
[5,"m"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object
[5,"m"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, first array member is not a valid class name or object
[5,"m"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, first array member is not a valid class name or object
[5,"m"] is_callable: false
[5,"m"] dyn: Error First array member is not a valid class name or object
[5,"m"] from: TypeError Failed to create closure from callable: first array member is not a valid class name or object
5 call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, no array or string given
5 array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, no array or string given
5 usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, no array or string given
5 is_callable: false
5 dyn: Error Value of type int is not callable
5 from: TypeError Failed to create closure from callable: no array or string given
null call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, no array or string given
null array_map: [1]
null usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, no array or string given
null is_callable: false
null dyn: Error Value of type null is not callable
null from: TypeError Failed to create closure from callable: no array or string given
{} call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, no array or string given
{} array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, no array or string given
{} usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, no array or string given
{} is_callable: false
{} dyn: Error Object of type A is not callable
{} from: TypeError Failed to create closure from callable: no array or string given
["A","i"] call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method A::i() cannot be called statically
["A","i"] array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, non-static method A::i() cannot be called statically
["A","i"] usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, non-static method A::i() cannot be called statically
["A","i"] is_callable: false
["A","i"] dyn: Error Non-static method A::i() cannot be called statically
["A","i"] from: TypeError Failed to create closure from callable: non-static method A::i() cannot be called statically
{"x":"A","y":"m"} call_user_func: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, array callback has to contain indices 0 and 1
{"x":"A","y":"m"} array_map: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, array callback has to contain indices 0 and 1
{"x":"A","y":"m"} usort: TypeError usort(): Argument #2 ($callback) must be a valid callback, array callback has to contain indices 0 and 1
{"x":"A","y":"m"} is_callable: false
{"x":"A","y":"m"} dyn: Error Array callback has to contain indices 0 and 1
{"x":"A","y":"m"} from: TypeError Failed to create closure from callable: array callback has to contain indices 0 and 1
