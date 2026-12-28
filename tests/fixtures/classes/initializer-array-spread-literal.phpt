--TEST--
A scalar unpack in a literal default is a compile error even when the class is unused
--FILE--
<?php
class Invalid {
    public array $rules = ['x' => 1, ...false];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, false given in %s on line 3
