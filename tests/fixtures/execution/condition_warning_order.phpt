--TEST--
Constant and runtime NaN coercions, reference conditions and mixed returns deliver warnings in order
--FILE--
<?php
namespace Probe;
set_error_handler(function ($severity, $message) {
    echo "$severity: $message\n";
});
var_dump(is_bool(\NAN xor \NAN));
var_dump(NAN xor false);
$number = NAN;
$alias =& $number;
if ($alias) echo "taken\n";
var_dump($number xor true);
set_error_handler(function ($severity, $message) {
    throw new \ErrorException($message);
});
function unchecked(): mixed {
    try {
        return $missing;
    } catch (\Throwable $e) {
        return 'inside';
    }
}
try {
    unchecked();
} catch (\ErrorException $e) {
    echo 'outside: ', $e->getMessage(), "\n";
}
--EXPECTF--

Warning: unexpected NAN value was coerced to bool in %s on line 6

Warning: unexpected NAN value was coerced to bool in %s on line 6
bool(true)
2: unexpected NAN value was coerced to bool
bool(true)
2: unexpected NAN value was coerced to bool
taken
2: unexpected NAN value was coerced to bool
bool(false)
outside: Undefined variable $missing
