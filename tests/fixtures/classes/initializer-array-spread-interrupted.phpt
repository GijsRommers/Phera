--TEST--
Class constants retry after a throwing warning handler and cache after a returning one
--FILE--
<?php
const L = [1];
class Example {
    const X = [...(array)(string)L];
    const TWICE = [...self::X, ...self::X];
}
set_error_handler(function () { throw new Exception('interrupt'); });
for ($i = 0; $i < 2; $i++) {
    try { var_dump(Example::X); }
    catch (Throwable $e) { echo $e->getMessage(), "\n"; }
}
try { var_dump(Example::TWICE); }
catch (Throwable $e) { echo $e->getMessage(), "\n"; }
set_error_handler(function ($severity, $message) { echo "$message\n"; });
echo json_encode(Example::TWICE), "\n";
echo json_encode(Example::TWICE), "\n";
echo json_encode(Example::X), "\n";
echo json_encode(Example::X), "\n";
--EXPECT--
interrupt
interrupt
interrupt
Array to string conversion
["Array","Array"]
["Array","Array"]
["Array"]
["Array"]
