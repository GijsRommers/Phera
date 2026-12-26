--TEST--
A number cannot be the name of a method
--FILE--
<?php
echo "not reached\n";
$object->{5}();
--EXPECTF--

Fatal error: Method name must be a string in %s on line 3
