--TEST--
Nested eval() without an end counts for memory_limit
--INI--
memory_limit=16M
fatal_error_backtraces=0
--FILE--
<?php
function f() {
    eval('f();');
}
try {
    f();
} catch (Throwable) {
}
echo "not here\n";
--EXPECTF--

Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate 2097152 bytes) in %s on line 3
