--TEST--
A generator that ended leaves nothing to destroy at the end of the request
--FILE--
<?php
class Plain {}
class Loud { function __destruct() { echo "~loud\n"; } }
$loud = new Loud;
unset($loud);
foreach ((function () { try { yield 1; } finally { echo "finally\n"; } })() as $x) {}
$a = new Plain;
$b = [new Plain];
register_shutdown_function(function () { echo "shutdown\n"; $GLOBALS['late'] = new Loud; });
echo "script ends\n";
--EXPECT--
~loud
finally
script ends
shutdown
~loud

