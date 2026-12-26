--TEST--
Surplus and variadic arguments of callbacks
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
var_dump(array_map(fn(...$a)=>func_get_args(),[1,2],[3,4]));
var_dump(array_map(function($x){return func_num_args().implode(",",func_get_args());},[1,2,3],[4,5,6],[7,8]));
$w=[1,2];
array_walk($w,function($v){echo func_num_args(),implode(",",func_get_args()),"\n";},"extra");
usort($w,function(...$a){return $a[1]<=>$a[0];});
print_r($w);
print_r(array_filter([1,2,3,4],function($v){return func_num_args()==2&&func_get_arg(1)%2;},ARRAY_FILTER_USE_BOTH));
--EXPECT--
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(3)
  }
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    int(4)
  }
}
array(3) {
  [0]=>
  string(6) "31,4,7"
  [1]=>
  string(6) "32,5,8"
  [2]=>
  string(5) "33,6,"
}
31,0,extra
32,1,extra
Array
(
    [0] => 2
    [1] => 1
)
Array
(
    [1] => 2
    [3] => 4
)
