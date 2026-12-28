--TEST--
A lossy key conversion warns before the runtime spread error
--FILE--
<?php
set_error_handler(function ($severity, $message) { echo "$message\n"; });
try { $x = [1.5 => 0, ...42]; }
catch (Error $e) { echo 'caught ', $e->getMessage(), "\n"; }
try { $x = [null => 0, ...42]; }
catch (Error $e) { echo 'caught ', $e->getMessage(), "\n"; }
try { $x = [9223372036854775807 => 0, ...[1], ...42]; }
catch (Error $e) { echo 'caught ', $e->getMessage(), "\n"; }
--EXPECT--
Implicit conversion from float 1.5 to int loses precision
caught Only arrays and Traversables can be unpacked, int given
Using null as an array offset is deprecated, use an empty string instead
caught Only arrays and Traversables can be unpacked, int given
caught Cannot add element to the array as the next element is already occupied
