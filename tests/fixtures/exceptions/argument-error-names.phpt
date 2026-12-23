--TEST--
Argument errors name the class of a closure and count a variadic parameter as none
--FILE--
<?php
namespace App;
class K {
    function made() { return function (int $x) { return $x; }; }
    static function made_static() { return static fn(int $x): string => $x; }
    function returning() { return function ($x): int { return "a$x"; }; }
    function two() { return function ($a, $b) {}; }
}
function make() { return function (int $x) {}; }
function variadic($a, ...$rest) {}
function optional($a, $b = 1) {}
function both($a, $b = 1, ...$rest) {}
$anonymous = new class {
    function takes(int $x) {}
    function closure() { return function (int $x) {}; }
};
foreach ([
    fn() => (new K)->made()('a'),
    fn() => K::made_static()('a'),
    fn() => (new K)->returning()('a'),
    fn() => (new K)->two()(1),
    fn() => make()('a'),
    fn() => \Closure::bind(function (int $x) {}, null, K::class)('a'),
    fn() => variadic(),
    fn() => optional(),
    fn() => both(),
    fn() => (function (...$all) { return count($all); })(),
    fn() => $anonymous->takes('a'),
    fn() => $anonymous->takes(),
    fn() => $anonymous->closure()('a'),
    fn() => $anonymous->closure()(),
    fn() => call_user_func([1, 2]),
    fn() => call_user_func(['K', 2]),
    fn() => [1, 2](),
    fn() => array_map([null, 'x'], []),
    fn() => get_debug_type($anonymous),
    fn() => get_debug_type(new class extends K {}),
    fn() => get_debug_type(new class implements \Countable { function count(): int { return 0; } }),
] as $run) {
    try {
        var_dump($run());
    } catch (\Throwable $e) {
        echo get_class($e), ' ', preg_replace('~/\S*?\.php~', 'here', $e->getMessage()), "\n";
    }
}
?>
--EXPECT--
TypeError App\K::{closure:App\K::made():4}(): Argument #1 ($x) must be of type int, string given, called in here on line 18
TypeError App\K::{closure:App\K::made_static():5}(): Argument #1 ($x) must be of type int, string given, called in here on line 19
TypeError App\K::{closure:App\K::returning():6}(): Return value must be of type int, string returned
ArgumentCountError Too few arguments to function App\K::{closure:App\K::two():7}(), 1 passed in here on line 21 and exactly 2 expected
TypeError {closure:App\make():9}(): Argument #1 ($x) must be of type int, string given, called in here on line 22
TypeError App\K::{closure:{closure:here:23}:23}(): Argument #1 ($x) must be of type int, string given, called in here on line 23
ArgumentCountError Too few arguments to function App\variadic(), 0 passed in here on line 24 and exactly 1 expected
ArgumentCountError Too few arguments to function App\optional(), 0 passed in here on line 25 and at least 1 expected
ArgumentCountError Too few arguments to function App\both(), 0 passed in here on line 26 and at least 1 expected
int(0)
TypeError class@anonymous(): Argument #1 ($x) must be of type int, string given, called in here on line 28
ArgumentCountError Too few arguments to function class@anonymous::takes(), 0 passed in here on line 29 and exactly 1 expected
TypeError class@anonymous(): Argument #1 ($x) must be of type int, string given, called in here on line 30
ArgumentCountError Too few arguments to function class@anonymous::{closure:class@anonymous(), 0 passed in here on line 31 and exactly 1 expected
TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, first array member is not a valid class name or object
TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, second array member is not a valid method
Error First array member is not a valid class name or object
TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, first array member is not a valid class name or object
string(15) "class@anonymous"
string(15) "App\K@anonymous"
string(19) "Countable@anonymous"
