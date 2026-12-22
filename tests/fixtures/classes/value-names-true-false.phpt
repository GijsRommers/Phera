--TEST--
Value names in error messages: true/false rather than bool
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true] as $v) {
    $name = var_export($v, true);
    try { $v->foo(); } catch (Throwable $e) { echo "method $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    $x = $v->x; echo "\n";
    $x = $v[0]; echo "\n";
    try { $x = [...$v]; } catch (Throwable $e) { echo "unpack $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $x = $v::class; } catch (Throwable $e) { echo "class $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $x = clone $v; } catch (Throwable $e) { echo "clone $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $x = count($v); } catch (Throwable $e) { echo "count $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $x = get_parent_class($v); } catch (Throwable $e) { echo "parent $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
}
?>
--EXPECTF--
method false: Error Call to a member function foo() on false
[Attempt to read property "x" on false] 
[Trying to access array offset on false] 
unpack false: Error Only arrays and Traversables can be unpacked, false given
class false: TypeError Cannot use "::class" on false
clone false: TypeError clone(): Argument #1 ($object) must be of type object, false given
count false: TypeError count(): Argument #1 ($value) must be of type Countable|array, false given
parent false: TypeError get_parent_class(): Argument #1 ($object_or_class) must be an object or a valid class name, false given
method true: Error Call to a member function foo() on true
[Attempt to read property "x" on true] 
[Trying to access array offset on true] 
unpack true: Error Only arrays and Traversables can be unpacked, true given
class true: TypeError Cannot use "::class" on true
clone true: TypeError clone(): Argument #1 ($object) must be of type object, true given
count true: TypeError count(): Argument #1 ($value) must be of type Countable|array, true given
parent true: TypeError get_parent_class(): Argument #1 ($object_or_class) must be an object or a valid class name, true given
