--TEST--
An exception that nothing catches, from a loader while a class is declared
--FILE--
<?php
spl_autoload_register(function ($name) {
    echo "load $name\n";
    if ($name === 'Two') throw new Exception('no more');
    eval("class $name extends Two {}");
});
function start() {
    new One(
        1
    );
}
start();
--EXPECTF--
load One
load Two

Fatal error: Uncaught Exception: no more in %s:4
Stack trace:
#0 %s(5) : eval()'d code(1): {closure:%s:2}('Two')
#1 %s(5): eval()
#2 %s(8): {closure:%s:2}('One')
#3 %s(12): start()
#4 {main}
  thrown in %s on line 4
