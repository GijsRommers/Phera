--TEST--
An array that is assigned into itself through a reference
--FILE--
<?php
function show($label, $value) { echo $label, ': '; var_dump($value); }
function append() { $d = &$a; $a[] = $d; show(__FUNCTION__, $a); }
function key_() { $d = &$a; $a['k'] = $d; show(__FUNCTION__, $a); }
function nested() { $d = &$a; $a['x']['y'] = $d; show(__FUNCTION__, $a); }
function own_name() { $a[] = $a; show(__FUNCTION__, $a); }
function from_null() { $a = null; $d = &$a; $a[] = $d; show(__FUNCTION__, $a); }
function filled() { $a = [1]; $d = &$a; $a[] = $d; show(__FUNCTION__, $a); }
function by_value() { $a = [1]; $a[] = $a; show(__FUNCTION__, $a); }
function static_() { static $a; $d = &$a; $a[] = $d; show(__FUNCTION__, $a); }
append(); key_(); nested(); own_name(); from_null(); filled(); by_value(); static_();
$d = &$a; $a[] = $d; show('global', $a);
--EXPECTF--
append: array(1) {
  [0]=>
  *RECURSION*
}
key_: array(1) {
  ["k"]=>
  *RECURSION*
}
nested: array(1) {
  ["x"]=>
  array(1) {
    ["y"]=>
    *RECURSION*
  }
}

Warning: Undefined variable $a in %s on line 6
own_name: array(1) {
  [0]=>
  NULL
}
from_null: array(1) {
  [0]=>
  *RECURSION*
}
filled: array(2) {
  [0]=>
  int(1)
  [1]=>
  *RECURSION*
}
by_value: array(2) {
  [0]=>
  int(1)
  [1]=>
  array(1) {
    [0]=>
    int(1)
  }
}
static_: array(1) {
  [0]=>
  *RECURSION*
}
global: array(1) {
  [0]=>
  *RECURSION*
}
