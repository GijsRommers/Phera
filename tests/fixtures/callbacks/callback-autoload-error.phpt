--TEST--
Callable strings use the last scope separator and preserve autoload exceptions
--FILE--
<?php
class ParentClass { static function st() { return 'ok'; } }
class Kid extends ParentClass {}
set_error_handler(function ($level, $message) { echo "$message\n"; });
var_dump(is_callable('Kid::parent::st'));
var_dump(call_user_func(['Kid', 'parent::st']));
spl_autoload_register(function ($name) { throw new Exception("loading $name"); });
foreach ([
    fn() => call_user_func('Kid::parent::st'),
    fn() => Closure::fromCallable('Bad::x'),
    fn() => call_user_func('Bad::x'),
    fn() => call_user_func_array(['Other', 'x'], []),
    fn() => is_callable('Unknown::x'),
    fn() => array_map('Bad::x', [1]),
] as $run) {
    try { $run(); }
    catch (Throwable $e) {
        echo get_class($e), ' ', $e->getMessage(), ' previous=', $e->getPrevious()?->getMessage(), "\n";
    }
}
--EXPECT--
bool(false)
Callables of the form ["Kid", "parent::st"] are deprecated
string(2) "ok"
TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Kid::parent" not found previous=
TypeError Failed to create closure from callable: class "Bad" not found previous=loading Bad
TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Bad" not found previous=loading Bad
TypeError call_user_func_array(): Argument #1 ($callback) must be a valid callback, class "Other" not found previous=loading Other
Exception loading Unknown previous=
Exception loading Bad previous=
