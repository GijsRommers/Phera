--TEST--
Closure::call binds for one call and releases in PHP's order
--FILE--
<?php
// $closure->call($object, ...): scope, statics, traces and release order.
class Box
{
    private int $value = 3;
    public function __construct(private string $name = 'box') {}
    public function __destruct() { echo "~{$this->name}\n"; }
}
$read = function (int $add = 0) { static $calls = 0; return ++$calls . ':' . ($this->value + $add) . ':' . self::class; };
$box = new Box();
for ($round = 0; $round < 3; $round++) { echo $read->call($box, $round), "\n"; }
$release = function ($argument) { $local = new Box('local'); echo "body\n"; return 5; };
echo $release->call(new Box('this'), new Box('argument')), "\n";
$self = (function () { return $this; })->call(new Box('returned'));
echo "returned\n";
unset($self);
$trace = function (...$all) {
    foreach (debug_backtrace() as $frame) {
        echo $frame['class'] ?? '-', $frame['type'] ?? '-', preg_replace('/:.*/', '', $frame['function']), '(', count($frame['args']), ') ';
    }
    echo "\n";
};
$trace->call($box, 1, 2);
$fails = function (string $text) { throw new Exception($text); };
foreach ([fn () => $fails->call($box, 'thrown'), fn () => $fails->call($box, []), fn () => $fails->call($box)] as $call) {
    try {
        $call();
    } catch (Throwable $error) {
        echo get_class($error), ': ', preg_replace(['/closure:[^}]*/', '/, called in.*/'], ['closure', ''], $error->getMessage()), "\n";
        echo $error->getTrace()[0]['function'] === 'call' ? 'in call' : 'in the closure', "\n";
    }
}
$reference = function (&$value) { $value++; return $value; };
$number = 1;
set_error_handler(function ($level, $message) { echo preg_replace('/closure:[^}]*/', 'closure', $message), "\n"; return true; });
echo $reference->call($box, $number), $number, "\n";
$static = static fn () => 1;
var_dump($static->call($box));
--EXPECT--
1:3:Box
2:4:Box
3:5:Box
body
~local
~this
~argument
5
returned
~returned
Box->{closure(2) Closure->call(3) 
Exception: thrown
in the closure
TypeError: Box::{closure}(): Argument #1 ($text) must be of type string, array given
in the closure
ArgumentCountError: Too few arguments to function Box::{closure}(), 0 passed and exactly 1 expected
in the closure
Box::{closure}(): Argument #1 ($value) must be passed by reference, value given
21
Cannot bind an instance to a static closure, this will be an error in PHP 9
NULL
~box
