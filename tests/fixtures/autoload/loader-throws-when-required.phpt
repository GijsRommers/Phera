--TEST--
A loader that throws while the class that waits for it is needed already
--FILE--
<?php
ini_set("fatal_error_backtraces", "0");
spl_autoload_register(function ($name) {
    echo "load $name\n";
    if ($name !== 'P') return;
    class Base { function f(): Countable { return $this; } }
    if (true) { class P extends Base { function f(): X { return new X; } } }
    throw new Exception("after $name");
});
spl_autoload_register(function ($name) { echo "second loader $name\n"; });
function declares() { class X extends P implements Countable { function count(): int { return 0; } } }
try { declares(); } catch (Exception $e) { echo 'caught ', $e->getMessage(), "\n"; } finally { echo "finally\n"; }
echo "goes on\n";
--EXPECTF--
load P

Fatal error: During inheritance of X with variance dependencies: Uncaught Exception: after P in %s:8
Stack trace:
#0 %s(11): {closure:%s:3}('P')
#1 %s(12): declares()
#2 {main} in %s on line 11
