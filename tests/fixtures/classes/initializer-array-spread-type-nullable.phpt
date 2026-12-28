--TEST--
A spread of an earlier ?float constant reports its initialized type
--FILE--
<?php
class Example {
    const ?float X = 3;
    const B = [...self::X];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, float given in %s on line 4
