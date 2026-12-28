--TEST--
Conversions in spread operands deliver warnings before the result is used
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "$message\n"; });
const LIST_VALUE = [1];
class Example { const ITEMS = [...(array) (string) LIST_VALUE]; }
var_dump(Example::ITEMS);
--EXPECT--
Array to string conversion
array(1) {
  [0]=>
  string(5) "Array"
}
