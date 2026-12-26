--TEST--
func_get_args() of a variadic function that changes its parameter
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function f(...$a){$b=func_get_args();$a[0]=9;$a[]=5;var_dump($b,func_get_args(),func_num_args(),$a);unset($a);var_dump(func_get_args());}
f(1,2,3);
f();
f(1);
--EXPECT--
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
int(3)
array(4) {
  [0]=>
  int(9)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(5)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(0) {
}
array(0) {
}
int(0)
array(2) {
  [0]=>
  int(9)
  [1]=>
  int(5)
}
array(0) {
}
array(1) {
  [0]=>
  int(1)
}
array(1) {
  [0]=>
  int(1)
}
int(1)
array(2) {
  [0]=>
  int(9)
  [1]=>
  int(5)
}
array(1) {
  [0]=>
  int(1)
}
