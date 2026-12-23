--TEST--
The text of an endless print_r() counts for memory_limit
--DESCRIPTION--
PHP reports a second fatal error, "__debuginfo() must return an array".
--INI--
memory_limit=16M
fatal_error_backtraces=0
--FILE--
<?php
class Endless {
    function __debugInfo() {
        return [new Endless];
    }
}
register_shutdown_function(fn () => print "shutdown\n");
try {
    print_r(new Endless);
} catch (Throwable) {
}
echo "not here\n";
--EXPECTF--

Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate %d bytes) in %s on line 9
%Ashutdown
