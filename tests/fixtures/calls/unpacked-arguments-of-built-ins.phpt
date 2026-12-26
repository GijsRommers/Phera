--TEST--
Arrays unpacked into built-in functions that take any number
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
all(function(){$l=[3,1,2];$a=[[1],[2,3],['k'=>4]];var_dump(max(...$l),min(5,...$l),array_merge(...$a),array_merge([0],...$a),array_merge(...[]),sprintf('%d-%d-%d',...$l),array_intersect_key(...[['a'=>1],['a'=>2]]),str_replace(...['a','b','aa']),in_array(...['needle'=>1,'haystack'=>[1]]),compact(...['l','zz']),array_diff(...[[1,2],[2]]),array_push($l,...[7,8]),$l,call_user_func_array('max',$l),max(...new ArrayIterator([1,9])));$r=1;$w=[&$r,2];var_dump(max(...$w));});
all(fn()=>max(...[]));
all(fn()=>max(...[1]));
all(fn()=>strlen(...['a','b']));
all(fn()=>array_merge(...[1,2]));
--EXPECT--

Warning: compact(): Undefined variable $zz in FILE on line 6
int(3)
int(1)
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  ["k"]=>
  int(4)
}
array(5) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
  [3]=>
  int(3)
  ["k"]=>
  int(4)
}
array(0) {
}
string(5) "3-1-2"
array(1) {
  ["a"]=>
  int(1)
}
string(2) "bb"
bool(true)
array(1) {
  ["l"]=>
  array(3) {
    [0]=>
    int(3)
    [1]=>
    int(1)
    [2]=>
    int(2)
  }
}
array(1) {
  [0]=>
  int(1)
}
int(5)
array(5) {
  [0]=>
  int(3)
  [1]=>
  int(1)
  [2]=>
  int(2)
  [3]=>
  int(7)
  [4]=>
  int(8)
}
int(8)
int(9)
int(2)
-- 200
ArgumentCountError: max() expects at least 1 argument, 0 given @7
#0 FILE(7): max()
#1 FILE(3): {closure:FILE:7}(7)
#2 FILE(7): all(Object(Closure))
#3 {main}
-- 200
TypeError: max(): Argument #1 ($value) must be of type array, int given @8
#0 FILE(8): max(1)
#1 FILE(3): {closure:FILE:8}(7)
#2 FILE(8): all(Object(Closure))
#3 {main}
-- 200
ArgumentCountError: strlen() expects exactly 1 argument, 2 given @9
#0 FILE(9): strlen('a', 'b')
#1 FILE(3): {closure:FILE:9}(7)
#2 FILE(9): all(Object(Closure))
#3 {main}
-- 200
TypeError: array_merge(): Argument #1 must be of type array, int given @10
#0 FILE(10): array_merge(1, 2)
#1 FILE(3): {closure:FILE:10}(7)
#2 FILE(10): all(Object(Closure))
#3 {main}
-- 200
