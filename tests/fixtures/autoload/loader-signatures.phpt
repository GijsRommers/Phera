--TEST--
Loaders with unusual parameters, and what they return
--FILE--
<?php
set_error_handler(function ($level, $message, $file, $line) { echo "[$message @$line]\n"; return true; });
function attempt(string $title, callable $loader, string $name): void
{
    echo "-- $title\n";
    spl_autoload_register($loader);
    try { echo json_encode(new $name), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/(, called)? in \S+ on line \d+|, called in .*/', '', $e->getMessage()), ' @', $e->getLine(), "\n"; }
    try { echo json_encode(class_exists($name)), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/(, called)? in \S+ on line \d+|, called in .*/', '', $e->getMessage()), ' @', $e->getLine(), "\n"; }
    spl_autoload_unregister($loader);
}
class Old1 { #[Deprecated('old loader')] function load($name) { make($name); } function get() { return $this->load(...); } }
function make($name) { eval("class $name { public \$made = 1; }"); }
attempt('none', function () { echo json_encode(func_get_args()), "\n"; make(func_get_arg(0)); }, 'None');
attempt('variadic', function (...$all) { echo json_encode($all), "\n"; make($all[0]); }, 'Variadic');
attempt('default', function ($name, $more = [1], $last = PHP_INT_SIZE) { echo json_encode([$more, $last, func_num_args()]), "\n"; make($name); }, 'Defaults');
attempt('too many', function ($name, $more) { make($name); }, 'TooMany');
attempt('reference', function (&$name) { $copy = $name; $name = 'changed'; make($copy); }, 'Reference');
attempt('int', function (int $name) { make($name); }, 'Number');
attempt('union', function (int|string $name) { make($name); }, 'Union');
attempt('object', function (stdClass $name) { make($name); }, 'NeedsObject');
attempt('return type', function ($name): int { make($name); return 'x'; }, 'Returned');
attempt('return string', function ($name): string { make($name); return 5; }, 'Converted');
attempt('never', function ($name): never { make($name); throw new Exception('never'); }, 'NeverReturns');
attempt('generator', function ($name) { echo "does not run\n"; yield 1; make($name); }, 'Lazily');
attempt('by reference', function &($name) { static $value = 1; make($name); return $value; }, 'ReturnsReference');
attempt('static', function ($name) { static $count = 0; echo ++$count, "\n"; if ($count == 2) make($name); }, 'Counted');
attempt('deprecated', (new Old1)->get(), 'Old');
attempt('no discard', #[NoDiscard] function ($name) { make($name); return 1; }, 'Kept');
attempt('sensitive', function (#[SensitiveParameter] $name) { echo get_class(debug_backtrace()[0]['args'][0]), "\n"; make($name); }, 'Sensitive');
attempt('warning', function ($name) { echo $undefined; make($name); }, 'Warned');
set_error_handler(function ($level, $message) { throw new ErrorException($message); });
attempt('handler throws', function ($name) { make($name); echo $undefined; }, 'Thrown');
attempt('handler throws first', function ($name) { echo $undefined; make($name); }, 'ThrownFirst');
--EXPECTF--
-- none
["None"]
{"made":1}
true
-- variadic
["Variadic"]
{"made":1}
true
-- default
[[1],8,1]
{"made":1}
true
-- too many
ArgumentCountError: Too few arguments to function {closure:%s:16}(), 1 passed and exactly 2 expected @16
ArgumentCountError: Too few arguments to function {closure:%s:16}(), 1 passed and exactly 2 expected @16
-- reference
[{closure:%s:17}(): Argument #1 ($name) must be passed by reference, value given @7]
{"made":1}
true
-- int
TypeError: {closure:%s:18}(): Argument #1 ($name) must be of type int, string given @18
TypeError: {closure:%s:18}(): Argument #1 ($name) must be of type int, string given @18
-- union
{"made":1}
true
-- object
TypeError: {closure:%s:20}(): Argument #1 ($name) must be of type stdClass, string given @20
TypeError: {closure:%s:20}(): Argument #1 ($name) must be of type stdClass, string given @20
-- return type
TypeError: {closure:%s:21}(): Return value must be of type int, string returned @21
true
-- return string
{"made":1}
true
-- never
Exception: never @23
true
-- generator
Error: Class "Lazily" not found @7
false
-- by reference
{"made":1}
true
-- static
1
Error: Class "Counted" not found @7
2
true
-- deprecated
[Method Old1::load() is deprecated, old loader @7]
{"made":1}
true
-- no discard
{"made":1}
true
-- sensitive
SensitiveParameterValue
{"made":1}
true
-- warning
[Undefined variable $undefined @30]
{"made":1}
true
-- handler throws
ErrorException: Undefined variable $undefined @31
true
-- handler throws first
ErrorException: Undefined variable $undefined @31
ErrorException: Undefined variable $undefined @31
