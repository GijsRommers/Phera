--TEST--
A property of a clone cannot be assigned
--FILE--
<?php
echo "not reached\n";
$a = new stdClass;
(clone $a)->list[] = 1;
--EXPECTF--

Fatal error: Cannot use result of built-in function in write context in %s on line 4
