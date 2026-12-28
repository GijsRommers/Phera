--TEST--
A returning warning handler runs once across repeated reads of a spread constant
--FILE--
<?php
const L = [1];
class C { const X = [...(array)(string)L]; }
set_error_handler(function ($severity, $message) { echo $message, "\n"; });
echo json_encode(C::X), "\n";
echo json_encode(C::X), "\n";
--EXPECT--
Array to string conversion
["Array"]
["Array"]
