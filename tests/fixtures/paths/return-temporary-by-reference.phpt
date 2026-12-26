--TEST--
A property of a new object cannot be returned by reference
--FILE--
<?php
echo "not reached\n";
function &first() {
    return (new ArrayObject)->list;
}
--EXPECTF--

Fatal error: Cannot use temporary expression in write context in %s on line 4
