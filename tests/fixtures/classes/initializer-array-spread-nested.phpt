--TEST--
A nested literal spread is diagnosed independently of unresolved siblings
--FILE--
<?php
function unused($options = [
    UNKNOWN,
    [...[1], ...(2 + 3)],
]) {}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, int given in %s on line 2
