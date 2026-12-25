--TEST--
A static method that calls itself without an end, with an array in every call, counts for memory_limit
--INI--
memory_limit=16M
fatal_error_backtraces=0
--FILE--
<?php
class Endless {
    static function down($n) { $held = [$n, $n]; return self::down($n + 1); }
}
try {
    Endless::down(1);
} catch (Throwable) {
}
echo "not here\n";
--EXPECTF--

Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate %d bytes) in %s on line 3
