--TEST--
exit() inside __debugInfo() ends with the error for a missing array
--FILE--
<?php
class Dump {
    function __debugInfo() {
        exit("bye\n");
    }
}
register_shutdown_function(fn () => print error_get_last()['message'] . "\n");
print_r(new Dump);
echo "not here\n";
--EXPECTF--
bye

Fatal error: __debuginfo() must return an array in %s on line 8
__debuginfo() must return an array
