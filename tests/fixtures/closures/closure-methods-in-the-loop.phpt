--TEST--
Closure::bind, bindTo, call and fromCallable, with their warnings and errors
--FILE--
<?php
class Box
{
    private int $value = 1;
    public function __construct(int $value = 1) { $this->value = $value; }
    public function reader(): Closure { return fn () => $this->value; }
    public function plain() { return $this->value; }
    public static function shared() { return static::class; }
}
class Other extends Box {}
function free($a = 'a') { return "free $a"; }

function attempt(Closure $call): void
{
    try {
        $result = $call();
        echo $result instanceof Closure ? 'closure' : json_encode($result), "\n";
    } catch (Error $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}

set_error_handler(function (int $level, string $message) { echo "warning: $message\n"; return true; });
function run(): void
{
    $read = function (int $add = 0) { return $this->value + $add; };
    for ($round = 0; $round < 2; $round++) {
        $bound = Closure::bind($read, new Box(10), Box::class);
        echo $bound(), $bound(5), "\n";
        echo $read->bindTo(new Other(20), Box::class)(), "\n";
        echo $read->call(new Box(30), 1), "\n";
        echo (new Box(40))->reader()->bindTo(new Box(41))(), "\n";
        echo Closure::fromCallable('free')('b'), Closure::fromCallable([new Box(50), 'plain'])(), "\n";
        echo Closure::fromCallable('Other::shared')(), Closure::fromCallable([Other::class, 'shared'])(), "\n";
        $same = Closure::fromCallable($bound);
        var_dump($same === $bound);
        $static = static fn () => isset($this);
        attempt(fn () => $static->bindTo(new Box()));
        attempt(fn () => Closure::bind($read, null, Box::class)());
        attempt(fn () => Closure::bind($read, new Box(), 'Missing'));
        attempt(fn () => (new Box())->plain(...)->bindTo(null));
        attempt(fn () => (new Box())->plain(...)->bindTo(new Other(60))());
        attempt(fn () => (new Box())->plain(...)->bindTo(new stdClass()));
        attempt(fn () => free(...)->bindTo(new Box(), Box::class));
        attempt(fn () => Closure::bind($read, new stdClass(), stdClass::class));
        attempt(fn () => Closure::fromCallable('missing'));
        attempt(fn () => Closure::bind($read));
        $counter = function () { static $n = 0; return ++$n; };
        $second = $counter->bindTo(null);
        echo $counter(), $counter(), $second(), $counter->bindTo(null)(), "\n";
    }
}
run();
--EXPECT--
1015
20
31
41
free b50
OtherOther
bool(true)
warning: Cannot bind an instance to a static closure, this will be an error in PHP 9
null
Error: Using $this when not in object context
warning: Class "Missing" not found
null
warning: Cannot unbind $this of method, this will be an error in PHP 9
null
60
warning: Cannot bind method Box::plain() to object of class stdClass, this will be an error in PHP 9
null
warning: Cannot rebind scope of closure created from function, this will be an error in PHP 9
null
warning: Cannot bind closure to scope of internal class stdClass, this will be an error in PHP 9
null
TypeError: Failed to create closure from callable: function "missing" not found or invalid function name
ArgumentCountError: Closure::bind() expects at least 2 arguments, 1 given
1213
1015
20
31
41
free b50
OtherOther
bool(true)
warning: Cannot bind an instance to a static closure, this will be an error in PHP 9
null
Error: Using $this when not in object context
warning: Class "Missing" not found
null
warning: Cannot unbind $this of method, this will be an error in PHP 9
null
60
warning: Cannot bind method Box::plain() to object of class stdClass, this will be an error in PHP 9
null
warning: Cannot rebind scope of closure created from function, this will be an error in PHP 9
null
warning: Cannot bind closure to scope of internal class stdClass, this will be an error in PHP 9
null
TypeError: Failed to create closure from callable: function "missing" not found or invalid function name
ArgumentCountError: Closure::bind() expects at least 2 arguments, 1 given
1213
