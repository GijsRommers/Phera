--TEST--
An exact float key and a later lossy key do not suppress a prior compile-time spread error
--FILE--
<?php
function invalid($x = [1.0 => 0, ...42, 1.5 => 0]) {}
echo "unreachable";
--EXPECTF--
Fatal error: Only arrays and Traversables can be unpacked, int given in %s on line 2
