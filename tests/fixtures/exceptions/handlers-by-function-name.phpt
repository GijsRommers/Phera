--TEST--
Exception and error handlers set by the name of a function
--FILE--
<?php
namespace App;

function report(\Throwable $error): void
{
    echo 'report: ', $error->getMessage(), "\n";
}

class Log
{
    public static function write(\Throwable $error): void
    {
        echo 'write: ', $error->getMessage(), "\n";
    }
}

spl_autoload_register(function (string $class) {
    echo "load $class\n";
});

// Names of functions, of a static method, and of nothing.
for ($i = 0; $i < 2; $i++) {
    var_dump(set_exception_handler('var_dump'));
    var_dump(set_exception_handler('App\report'));
    var_dump(set_exception_handler('\App\REPORT'));
    var_dump(set_exception_handler('App\Log::write'));
    var_dump(set_exception_handler(null));
    var_dump(set_error_handler('is_int'));
    restore_error_handler();
    for ($j = 0; $j < 5; $j++) {
        restore_exception_handler();
    }
}
foreach (['App\missing', '', 'App\Missing::write', 'App\Log::missing'] as $name) {
    foreach (['set_exception_handler', 'set_error_handler'] as $set) {
        try {
            $set($name);
        } catch (\TypeError $error) {
            echo $error->getMessage(), "\n";
        }
    }
    try {
        set_exception_handler($name);
    } catch (\TypeError $error) {
        echo $error->getMessage(), "\n";
    }
}
var_dump(get_exception_handler(), get_error_handler());

// A warning goes to the handler that a name set.
function warn(int $level, string $message): bool
{
    echo "warn: $message\n";
    return true;
}
set_error_handler('App\warn');
echo $undefined;
restore_error_handler();

set_exception_handler('App\report');
throw new \LogicException('thrown');
--EXPECT--
NULL
string(8) "var_dump"
string(10) "App\report"
string(11) "\App\REPORT"
string(14) "App\Log::write"
NULL
NULL
string(8) "var_dump"
string(10) "App\report"
string(11) "\App\REPORT"
string(14) "App\Log::write"
NULL
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, function "App\missing" not found or invalid function name
set_error_handler(): Argument #1 ($callback) must be a valid callback or null, function "App\missing" not found or invalid function name
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, function "App\missing" not found or invalid function name
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, function "" not found or invalid function name
set_error_handler(): Argument #1 ($callback) must be a valid callback or null, function "" not found or invalid function name
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, function "" not found or invalid function name
load App\Missing
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, class "App\Missing" not found
load App\Missing
set_error_handler(): Argument #1 ($callback) must be a valid callback or null, class "App\Missing" not found
load App\Missing
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, class "App\Missing" not found
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, class App\Log does not have a method "missing"
set_error_handler(): Argument #1 ($callback) must be a valid callback or null, class App\Log does not have a method "missing"
set_exception_handler(): Argument #1 ($callback) must be a valid callback or null, class App\Log does not have a method "missing"
NULL
NULL
warn: Undefined variable $undefined
report: thrown
