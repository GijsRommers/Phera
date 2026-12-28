--TEST--
A known non-array self constant in a method expression fails during compilation
--FILE--
<?php
class Invalid {
    const BAD = 42;
    public function f() { return [...self::BAD]; }
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, int given in %s on line 4
