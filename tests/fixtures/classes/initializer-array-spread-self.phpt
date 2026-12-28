--TEST--
An earlier scalar class constant is known when folding a self spread
--FILE--
<?php
class Invalid {
    private const SOURCE = 'string';
    const RULES = [...self::SOURCE];
}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, string given in %s on line 4
