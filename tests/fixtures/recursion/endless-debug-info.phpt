--TEST--
__debugInfo() that always returns another object ends with an Error
--INI--
zend.max_allowed_stack_size=1M
--FILE--
<?php
class Endless {
    function __debugInfo() {
        return [new Endless];
    }
}
print_r(new Endless, true);
echo "not here\n";
--EXPECTF--
Warning: Uncaught Error: Maximum call stack size of 999424 bytes (zend.max_allowed_stack_size - zend.reserved_stack_size) reached. Infinite recursion? in %s:4
Stack trace:
#0 [internal function]: Endless->__debugInfo()
#1 %s(7): print_r(Object(Endless), true)
#2 {main}
  thrown in %s on line 4

Fatal error: __debuginfo() must return an array in %s on line 7
