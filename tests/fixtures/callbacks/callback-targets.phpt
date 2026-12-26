--TEST--
Object current and unknown variadic names through indirect native calls
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "$message\n"; });
$o = (object) ['first' => 17, 'second' => 23];
var_dump(call_user_func('current', $o));
var_dump((new ReflectionFunction('current'))->invoke($o));
var_dump(iterator_apply(new ArrayIterator([1]), 'current', [$o]));
var_dump(current((object) []));
foreach (['max', 'min'] as $name) {
    try { call_user_func_array($name, [1, 'x' => 2]); }
    catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
    try { $name(...[1, 'values' => 2]); }
    catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
    var_dump($name(value: [1, 2]));
}
--EXPECT--
current(): Calling current() on an object is deprecated
int(17)
current(): Calling current() on an object is deprecated
int(17)
current(): Calling current() on an object is deprecated
int(1)
current(): Calling current() on an object is deprecated
bool(false)
max() does not accept unknown named parameters
max() does not accept unknown named parameters
int(2)
min() does not accept unknown named parameters
min() does not accept unknown named parameters
int(1)
