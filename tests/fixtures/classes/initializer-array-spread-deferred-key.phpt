--TEST--
Key warnings survive deferred class constants, properties and omitted arguments
--FILE--
<?php
set_error_handler(function ($severity, $message) { echo "$message\n"; });
class A { const X = [1.5 => 0, ...42]; }
class B { public $bad = [null => 0, ...42]; }
function lazy($x = [1.5 => 0, ...42]) {}
try { var_dump(A::X); } catch (Error $e) { echo $e->getMessage(),"\n"; }
try { new B; } catch (Error $e) { echo $e->getMessage(),"\n"; }
try { lazy(); } catch (Error $e) { echo $e->getMessage(),"\n"; }
--EXPECT--
Implicit conversion from float 1.5 to int loses precision
Only arrays can be unpacked in constant expression
Using null as an array offset is deprecated, use an empty string instead
Only arrays can be unpacked in constant expression
Implicit conversion from float 1.5 to int loses precision
Only arrays can be unpacked in constant expression
