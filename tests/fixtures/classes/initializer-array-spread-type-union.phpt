--TEST--
A spread of an earlier float|bool constant reports its initialized type
--FILE--
<?php
class Example {
    const float|bool X = 3;
    const B = [...self::X];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, float given in %s on line 4
