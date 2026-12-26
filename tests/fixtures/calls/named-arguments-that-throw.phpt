--TEST--
What named arguments hold is released when a later one throws
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
class D{public function __construct(public $n){} public function __destruct(){echo "~$this->n ";} public function __toString(){return "D$this->n";}} function boom($x){throw new Exception("b$x");} function add($a,$b,$c=1){return "$a$b$c";} for($i=0;$i<3;$i++){
show(fn()=>add(b:new D(1),a:boom(2)));
show(fn()=>add(b:new D(1),a:new D(2)));
show(fn()=>str_replace(subject:new D(1),search:new D(2),replace:boom(3)));
show(fn()=>str_replace(subject:new D(1),search:'1',replace:new D(3)));
show(fn()=>json_decode(boom(1),flags:1));
show(fn()=>number_format(boom(4),thousands_separator:'x')); } function g(){ try { return add(b:new D(5),a:boom(6)); } catch(Exception $e){ return number_format(1000,thousands_separator:'x').number_format(1234.5,1); } } show('g');
show('g');
show(fn()=>add(c:new D(7),b:new D(8),a:new D(9)));
--EXPECT--
~1 Exception: b2 @4
  boom([2])
  {closure:FILE:5}([])
  show([{}])
~2 ~1 "D2D11"
~2 ~1 Exception: b3 @4
  boom([3])
  {closure:FILE:7}([])
  show([{}])
~3 ~1 "DD3"
Exception: b1 @4
  boom([1])
  {closure:FILE:9}([])
  show([{}])
Exception: b4 @4
  boom([4])
  {closure:FILE:10}([])
  show([{}])
~1 Exception: b2 @4
  boom([2])
  {closure:FILE:5}([])
  show([{}])
~2 ~1 "D2D11"
~2 ~1 Exception: b3 @4
  boom([3])
  {closure:FILE:7}([])
  show([{}])
~3 ~1 "DD3"
Exception: b1 @4
  boom([1])
  {closure:FILE:9}([])
  show([{}])
Exception: b4 @4
  boom([4])
  {closure:FILE:10}([])
  show([{}])
~1 Exception: b2 @4
  boom([2])
  {closure:FILE:5}([])
  show([{}])
~2 ~1 "D2D11"
~2 ~1 Exception: b3 @4
  boom([3])
  {closure:FILE:7}([])
  show([{}])
~3 ~1 "DD3"
Exception: b1 @4
  boom([1])
  {closure:FILE:9}([])
  show([{}])
Exception: b4 @4
  boom([4])
  {closure:FILE:10}([])
  show([{}])
~5 "1x0001,234.5"
~5 "1x0001,234.5"
~9 ~8 ~7 "D9D8D7"
