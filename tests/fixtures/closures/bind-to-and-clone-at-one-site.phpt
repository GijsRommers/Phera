--TEST--
bindTo() and clone at one place in the code: scope, statics, captures, warnings
--FILE--
<?php
set_error_handler(function (int $level, string $message) { echo 'Warning: ', $message, "\n"; return true; });
class Counter
{
    private int $step = 2;
}
class Big extends Counter
{
    private int $step = 10;
}
$captured = 1;
$next = function () use (&$captured) {
    static $calls = 0;
    ++$calls;

    return [isset($this) ? $this::class : null, static::class, $this->step ?? null, $calls, ++$captured];
};
foreach ([[new Counter], [new Big, Counter::class], [new Big, 'Big'], [new Counter, new Big], [null, Big::class]] as $arguments) {
    foreach ([1, 2] as $ignored) {
        $bound = count($arguments) === 1
            ? $next->bindTo($arguments[0])
            : $next->bindTo($arguments[0], $arguments[1]);
        $copy = clone $bound;
        try {
            echo json_encode([$bound(), $bound(), $copy()]), "\n";
        } catch (Error $error) {
            echo $error->getMessage(), "\n";
        }
    }
}
$static = static fn() => 1;
$method = (new ArrayObject([1]))->count(...);
foreach ([1, 2] as $ignored) {
    var_dump($static->bindTo(new Counter), $next->bindTo(null, 'Missing'), $method->bindTo(new Counter));
    var_dump($next->bindTo(new Counter, 'ArrayObject'));
}
--EXPECT--
[["Counter","Counter",null,1,2],["Counter","Counter",null,2,3],["Counter","Counter",null,1,4]]
[["Counter","Counter",null,1,5],["Counter","Counter",null,2,6],["Counter","Counter",null,1,7]]
[["Big","Big",2,1,8],["Big","Big",2,2,9],["Big","Big",2,1,10]]
[["Big","Big",2,1,11],["Big","Big",2,2,12],["Big","Big",2,1,13]]
[["Big","Big",10,1,14],["Big","Big",10,2,15],["Big","Big",10,1,16]]
[["Big","Big",10,1,17],["Big","Big",10,2,18],["Big","Big",10,1,19]]
[["Counter","Counter",null,1,20],["Counter","Counter",null,2,21],["Counter","Counter",null,1,22]]
[["Counter","Counter",null,1,23],["Counter","Counter",null,2,24],["Counter","Counter",null,1,25]]
Using $this when not in object context
Using $this when not in object context
Warning: Cannot bind an instance to a static closure, this will be an error in PHP 9
Warning: Class "Missing" not found
Warning: Cannot bind method ArrayObject::count() to object of class Counter, this will be an error in PHP 9
NULL
NULL
NULL
Warning: Cannot bind closure to scope of internal class ArrayObject, this will be an error in PHP 9
NULL
Warning: Cannot bind an instance to a static closure, this will be an error in PHP 9
Warning: Class "Missing" not found
Warning: Cannot bind method ArrayObject::count() to object of class Counter, this will be an error in PHP 9
NULL
NULL
NULL
Warning: Cannot bind closure to scope of internal class ArrayObject, this will be an error in PHP 9
NULL
