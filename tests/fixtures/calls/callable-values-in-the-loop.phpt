--TEST--
Every form of a callable value finds the same function, method or error
--FILE--
<?php
// Every form of a callable value, called directly and through call_user_func.
namespace App;

class Base
{
    protected function hidden() { return 'hidden'; }
    public static function make(...$arguments) { return static::class . ':' . implode(',', $arguments); }
    public function who($suffix = '') { return static::class . $suffix; }
}
class Child extends Base
{
    private function secret() { return 'secret'; }
    public function inside() { $call = [$this, 'secret']; return $call() . call_user_func([$this, 'hidden']); }
    public function __invoke($a, $b = 'default') { return "$a/$b"; }
}
class Magic
{
    public function __call($name, $arguments) { return "$name(" . implode(',', $arguments) . ')'; }
    public static function __callStatic($name, $arguments) { return "::$name(" . implode(',', $arguments) . ')'; }
}
function plain($a = 'none', $b = 'none') { return "plain $a $b"; }
function add_one(&$value) { $value++; return $value; }

function attempt(callable $call): void
{
    try {
        echo $call(), "\n";
    } catch (\Error $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}

function run(): void
{
    $child = new Child();
    $magic = new Magic();
    $callables = [
        'App\plain', '\App\plain', plain(...), 'strtoupper', strtoupper(...), 'App\Child::make',
        [Child::class, 'make'], [$child, 'make'], Child::make(...), [$child, 'who'], [$child, 'WHO'], $child->who(...),
        $child, [$child, '__invoke'], [$magic, 'any'], [Magic::class, 'any'], $magic->any(...), Magic::any(...),
        fn ($a = 0) => "arrow $a", static function (...$all) { return count($all); },
    ];
    for ($round = 0; $round < 2; $round++) {
        foreach ($callables as $callable) {
            echo $callable('x'), ' ', call_user_func($callable, 'x'), ' ', call_user_func_array($callable, ['x']), "\n";
        }
        echo $child->inside(), "\n";
        $value = 1;
        $increment = 'App\add_one';
        $increment($value);
        echo $value, "\n";
        echo @call_user_func($increment, $value), $value, "\n";
        echo call_user_func_array($increment, [&$value]), $value, "\n";
        echo call_user_func_array('App\plain', ['b' => 'named']), "\n";
        attempt(function () use ($child) { $call = [$child, 'secret']; return $call(); });
        attempt(function () use ($child) { $call = [$child, 'missing']; return $call(); });
        attempt(function () { $call = 'App\Child::who'; return $call(); });
        attempt(function () { $call = 'App\missing'; return $call(); });
        attempt(function () { $call = ['App\Missing', 'm']; return $call(); });
        attempt(function () { $call = [1, 2, 3]; return $call(); });
        attempt(function () { $call = 5; return $call(); });
        attempt(fn () => call_user_func('App\missing'));
        attempt(fn () => call_user_func(['App\Child', 'who']));
        attempt(fn () => call_user_func([new Child(), 'secret']));
    }
}
run();
--EXPECT--
plain x none plain x none plain x none
plain x none plain x none plain x none
plain x none plain x none plain x none
X X X
X X X
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Childx App\Childx App\Childx
App\Childx App\Childx App\Childx
App\Childx App\Childx App\Childx
x/default x/default x/default
x/default x/default x/default
any(x) any(x) any(x)
::any(x) ::any(x) ::any(x)
any(x) any(x) any(x)
::any(x) ::any(x) ::any(x)
arrow x arrow x arrow x
1 1 1
secrethidden
2
32
33
plain none named
Error: Call to private method App\Child::secret() from global scope
Error: Call to undefined method App\Child::missing()
Error: Non-static method App\Base::who() cannot be called statically
Error: Call to undefined function App\missing()
Error: Class "App\Missing" not found
Error: Array callback must have exactly two elements
Error: Value of type int is not callable
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, function "App\missing" not found or invalid function name
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method App\Child::who() cannot be called statically
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method App\Child::secret()
plain x none plain x none plain x none
plain x none plain x none plain x none
plain x none plain x none plain x none
X X X
X X X
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Child:x App\Child:x App\Child:x
App\Childx App\Childx App\Childx
App\Childx App\Childx App\Childx
App\Childx App\Childx App\Childx
x/default x/default x/default
x/default x/default x/default
any(x) any(x) any(x)
::any(x) ::any(x) ::any(x)
any(x) any(x) any(x)
::any(x) ::any(x) ::any(x)
arrow x arrow x arrow x
1 1 1
secrethidden
2
32
33
plain none named
Error: Call to private method App\Child::secret() from global scope
Error: Call to undefined method App\Child::missing()
Error: Non-static method App\Base::who() cannot be called statically
Error: Call to undefined function App\missing()
Error: Class "App\Missing" not found
Error: Array callback must have exactly two elements
Error: Value of type int is not callable
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, function "App\missing" not found or invalid function name
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method App\Child::who() cannot be called statically
TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method App\Child::secret()
