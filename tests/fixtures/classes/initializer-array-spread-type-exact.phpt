--TEST--
A spread of an earlier int|float constant reports its initialized type
--FILE--
<?php
class Example {
    const int|float X = 3;
    const B = [...self::X];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, int given in %s on line 4
