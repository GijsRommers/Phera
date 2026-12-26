--TEST--
An element of a new object cannot be assigned
--FILE--
<?php
echo "not reached\n";
(new ArrayObject)['t'] = 1;
--EXPECTF--

Fatal error: Cannot use temporary expression in write context in %s on line 3
