--TEST--
exit() with array argument throws TypeError; array_map argument naming
--FILE--
<?php
try { exit([]); } catch (Throwable $e) { echo "exit: ", get_class($e), ' ', $e->getMessage(), "\n"; }
try { array_map(null, [1], false); } catch (Throwable $e) { echo "map3: ", get_class($e), ' ', $e->getMessage(), "\n"; }
try { array_map(null, false); } catch (Throwable $e) { echo "map2: ", get_class($e), ' ', $e->getMessage(), "\n"; }
try { array_map(null, [1], [2], null); } catch (Throwable $e) { echo "map4: ", get_class($e), ' ', $e->getMessage(), "\n"; }
?>
--EXPECTF--
exit: TypeError exit(): Argument #1 ($status) must be of type string|int, array given
map3: TypeError array_map(): Argument #3 must be of type array, false given
map2: TypeError array_map(): Argument #2 ($array) must be of type array, false given
map4: TypeError array_map(): Argument #4 must be of type array, null given
