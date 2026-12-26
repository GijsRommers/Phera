--TEST--
What a compound assignment leaves of an undefined variable
--FILE--
<?php
foreach (['-=', '*=', '+=', '.=', '%=', '|='] as $n => $op) {
    foreach (['[]', 'new stdClass', '2'] as $m => $right) {
        echo "\$b $op $right\n";
        $assign = "try { \$b $op $right; } catch (Error \$e) { echo get_class(\$e), ': ', \$e->getMessage(), \"\\n\"; }";
        eval("function f{$n}_$m() { $assign $assign unset(\$e); var_dump(get_defined_vars()); }");
        "f{$n}_$m"();
    }
}
function same_array() { $d = [1]; $d .= $d; var_dump($d); }
function steps() { $b++; $c--; ++$d; --$e; var_dump(get_defined_vars()); }
function same_undefined() { $b .= $b; var_dump(get_defined_vars()); }
function handler_throws() {
    set_error_handler(function ($n, $m) { throw new Exception($m); });
    try { $b += 1; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
    restore_error_handler();
    unset($e);
    var_dump(get_defined_vars());
}
same_array(); steps(); same_undefined(); handler_throws();
--EXPECTF--
$b -= []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null - array
TypeError: Unsupported operand types: null - array
array(1) {
  ["b"]=>
  NULL
}
$b -= new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null - stdClass
TypeError: Unsupported operand types: null - stdClass
array(1) {
  ["b"]=>
  NULL
}
$b -= 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  int(-4)
}
$b *= []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null * array
TypeError: Unsupported operand types: null * array
array(1) {
  ["b"]=>
  NULL
}
$b *= new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null * stdClass
TypeError: Unsupported operand types: null * stdClass
array(1) {
  ["b"]=>
  NULL
}
$b *= 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  int(0)
}
$b += []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null + array
TypeError: Unsupported operand types: null + array
array(1) {
  ["b"]=>
  NULL
}
$b += new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null + stdClass
TypeError: Unsupported operand types: null + stdClass
array(1) {
  ["b"]=>
  NULL
}
$b += 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  int(4)
}
$b .= []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1

Warning: Array to string conversion in %s(6) : eval()'d code on line 1

Warning: Array to string conversion in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  string(10) "ArrayArray"
}
$b .= new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
Error: Object of class stdClass could not be converted to string
Error: Object of class stdClass could not be converted to string
array(1) {
  ["b"]=>
  NULL
}
$b .= 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  string(2) "22"
}
$b %= []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null % array
TypeError: Unsupported operand types: null % array
array(1) {
  ["b"]=>
  NULL
}
$b %= new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null % stdClass
TypeError: Unsupported operand types: null % stdClass
array(1) {
  ["b"]=>
  NULL
}
$b %= 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  int(0)
}
$b |= []

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null | array
TypeError: Unsupported operand types: null | array
array(1) {
  ["b"]=>
  NULL
}
$b |= new stdClass

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
TypeError: Unsupported operand types: null | stdClass
TypeError: Unsupported operand types: null | stdClass
array(1) {
  ["b"]=>
  NULL
}
$b |= 2

Warning: Undefined variable $b in %s(6) : eval()'d code on line 1
array(1) {
  ["b"]=>
  int(2)
}

Warning: Array to string conversion in %s on line 10
string(10) "ArrayArray"

Warning: Undefined variable $b in %s on line 11

Warning: Undefined variable $c in %s on line 11

Warning: Decrement on type null has no effect, this will change in the next major version of PHP in %s on line 11

Warning: Undefined variable $d in %s on line 11

Warning: Undefined variable $e in %s on line 11

Warning: Decrement on type null has no effect, this will change in the next major version of PHP in %s on line 11
array(4) {
  ["b"]=>
  int(1)
  ["c"]=>
  NULL
  ["d"]=>
  int(1)
  ["e"]=>
  NULL
}

Warning: Undefined variable $b in %s on line 12

Warning: Undefined variable $b in %s on line 12
array(1) {
  ["b"]=>
  string(0) ""
}
Undefined variable $b
array(1) {
  ["b"]=>
  int(1)
}
