--TEST--
The text of an endless json_encode() counts for memory_limit
--INI--
memory_limit=16M
fatal_error_backtraces=0
--FILE--
<?php
class Endless implements JsonSerializable {
    function jsonSerialize(): array {
        return [new Endless];
    }
}
register_shutdown_function(fn () => print "shutdown\n");
try {
    json_encode(new Endless, JSON_PRETTY_PRINT, 1_000_000);
} catch (Throwable) {
}
echo "not here\n";
--EXPECTF--

Fatal error: Allowed memory size of 16777216 bytes exhausted (tried to allocate %d bytes) in %s on line 9
shutdown
