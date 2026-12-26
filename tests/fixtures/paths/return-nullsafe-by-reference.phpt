--TEST--
A nullsafe chain cannot be returned by reference
--FILE--
<?php
echo "not reached\n";
function &first($a) {
    return $a?->list;
}
--EXPECTF--

Fatal error: Cannot take reference of a nullsafe chain in %s on line 4
