--TEST--
A known non-array self constant in a property expression fails during compilation
--FILE--
<?php
class Invalid {
    const BAD = 42;
    public array $value = [...self::BAD];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, int given in %s on line 4
