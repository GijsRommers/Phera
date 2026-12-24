--TEST--
A reference in an array that code returned
--FILE--
<?php
// Binding a reference into an array that code returned.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
class Magic {
    private $data = ['list' => [1, 'text' => 'abc', 'null' => null, 'false' => false, 'list' => ['k' => 2]], 'number' => 5];
    function __construct() { $this->data['list']['object'] = new ArrayObject([1]); }
    function __get($name) { echo "get $name\n"; return $this->data[$name] ?? null; }
}
class Dimensions implements ArrayAccess {
    function offsetGet($offset): mixed { echo "offsetGet\n"; return [1, 'null' => null]; }
    function offsetSet($offset, $value): void { echo "offsetSet\n"; }
    function offsetExists($offset): bool { return true; }
    function offsetUnset($offset): void {}
}
$magic = new Magic; $dimensions = new Dimensions; $x = 1;
attempt('element', function () use ($magic, &$x) { $magic->list[0] = &$x; });
attempt('new element', function () use ($magic, &$x) { $magic->list[] = &$x; });
attempt('in an array', function () use ($magic, &$x) { $magic->list['list']['k'] = &$x; });
attempt('in a number', function () use ($magic, &$x) { $magic->list[0][1] = &$x; });
attempt('in a string', function () use ($magic, &$x) { $magic->list['text'][1] = &$x; });
attempt('in a letter', function () use ($magic, &$x) { $magic->list['text'][1][2] = &$x; });
attempt('in null', function () use ($magic, &$x) { $magic->list['null'][1][2] = &$x; });
attempt('in false', function () use ($magic, &$x) { $magic->list['false'][1] = &$x; });
attempt('in an object', function () use ($magic, &$x) { $magic->list['object'][1] = &$x; });
attempt('missing', function () use ($magic, &$x) { $magic->list['missing'][1] = &$x; });
attempt('number', function () use ($magic, &$x) { $magic->number[1] = &$x; });
attempt('null', function () use ($magic, &$x) { $magic->nothing[1] = &$x; });
attempt('dimension', function () use ($dimensions, &$x) { $dimensions[1]['new'] = &$x; });
attempt('dimension of a number', function () use ($dimensions, &$x) { $dimensions[1][0][5] = &$x; });
--EXPECT--
-- element
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot assign by reference to an array dimension of an object
-- new element
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot assign by reference to an array dimension of an object
-- in an array
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot assign by reference to an array dimension of an object
-- in a number
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot use a scalar value as an array
-- in a string
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot create references to/from string offsets
-- in a letter
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot use string offset as an array
-- in null
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot assign by reference to an array dimension of an object
-- in false
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
warning: Automatic conversion of false to array is deprecated
Error: Cannot assign by reference to an array dimension of an object
-- in an object
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
-- missing
get list
warning: Indirect modification of overloaded property Magic::$list has no effect
Error: Cannot assign by reference to an array dimension of an object
-- number
get number
warning: Indirect modification of overloaded property Magic::$number has no effect
Error: Cannot use a scalar value as an array
-- null
get nothing
warning: Indirect modification of overloaded property Magic::$nothing has no effect
Error: Cannot assign by reference to an array dimension of an object
-- dimension
offsetGet
warning: Indirect modification of overloaded element of Dimensions has no effect
Error: Cannot assign by reference to an array dimension of an object
-- dimension of a number
offsetGet
warning: Indirect modification of overloaded element of Dimensions has no effect
Error: Cannot use a scalar value as an array
