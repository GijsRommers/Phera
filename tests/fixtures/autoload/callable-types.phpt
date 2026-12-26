--TEST--
Checking a value against callable loads the class it names
--FILE--
<?php
// Checking a value against `callable` loads the class it names, in every
// place that checks one.
$declared = 0;
spl_autoload_register(function (string $class) use (&$declared) {
    echo "  load $class";
    foreach (array_slice(debug_backtrace(), 1) as $call) {
        echo ' < ', isset($call['class']) ? $call['class'] . $call['type'] : '', short($call['function']), ':', $call['line'] ?? '-';
    }
    echo "\n";
    if (str_starts_with($class, 'Thrown')) {
        throw new LogicException("no $class");
    }
    if (str_starts_with($class, 'Lazy')) {
        eval("class $class {
            static function go() { return __METHOD__; }
            function own() {}
            private static function hidden() {}
            protected static function guarded() {}
        }");
    }
    if (str_starts_with($class, 'Magic')) {
        eval("class $class { static function __callStatic(\$name, \$arguments) { return \$name; } }");
    }
});

function one(callable $call) { return is_string($call) ? $call : 'array'; }
function optional(?callable $call = null, int $more = 0) { return $more; }
function either(callable|string $call) { return $call; }
function number(int|callable $call) { return gettype($call); }
function several(int $first, callable ...$calls) { return count($calls); }
function reference(callable &$call) { return 'reference'; }
function second(callable $first, callable $second, int $third) { return $third; }
function back($value): callable { return $value; }
function maybe($value): ?callable { return $value; }
function &backReference(&$value): callable { return $value; }
function finally_($value): callable { try { return $value; } finally { echo "  finally\n"; } }
function generated(callable $call) { yield 1; }
class Uses {
    public function __construct(callable $call) {}
    public function method(callable $call): callable { return $call; }
    public static function fixed(callable $call) { return 'fixed'; }
    public function __invoke(callable $call) { return 'invoked'; }
    public function __call($name, $arguments) { return one(...$arguments); }
    public function __toString(): string { return 'text'; }
}
class Child extends Uses { public function __construct($call) { parent::__construct($call); } }
function text(string $text, callable $call, string $other) { return $text . $other; }

function short(string $name) { return preg_replace('~/.*?\.php~', 'file', $name); }
function show(string $title, callable $run): void
{
    echo "$title\n";
    try {
        echo '  ', json_encode($run()), "\n";
    } catch (Throwable $error) {
        echo '  ', get_class($error), ': ', preg_replace(['/, called in .*/', '~ in /\S+~'], '', $error->getMessage()), ' at ', $error->getLine(), "\n";
        foreach ($error->getTrace() as $call) {
            echo '    ', short($call['function']), ':', $call['line'] ?? '-', "\n";
        }
        if ($error->getPrevious()) echo "    previous\n";
    }
}

foreach (['go', 'own', 'hidden', 'guarded', 'missing'] as $n => $method) {
    show("array $method", fn() => one(["LazyA$n", $method]));
    show("string $method", fn() => one("LazyB$n::$method"));
    show("return array $method", fn() => gettype(back(["LazyC$n", $method])));
    show("return string $method", fn() => gettype(back("LazyD$n::$method")));
}
foreach (['Absent', 'Thrown', 'Magic', '\Lazy_'] as $n => $class) {
    show("array $class", fn() => one(["{$class}A", 'go']));
    show("string $class", fn() => one("{$class}B::go"));
    show("return array $class", fn() => gettype(back(["{$class}C", 'go'])));
    show("return string $class", fn() => gettype(back("{$class}D::go")));
}
show('again', function () { try { one(['Absent1', 'x']); } catch (TypeError) {} return one(['Absent1', 'x']); });
show('nullable', fn() => optional(['LazyE', 'go'], 4));
show('named', fn() => optional(more: 5, call: ['LazyF', 'go']));
show('string wins', fn() => either('LazyG::go'));
show('array of a union', fn() => either(['LazyH', 'go']));
show('int or callable', fn() => [number('LazyI::go'), number('12')]);
show('int or no callable', fn() => number('Absent2::go'));
show('variadic', fn() => several(1, ['LazyJ', 'go'], 'LazyK::go'));
show('variadic fails', fn() => several(1, ['LazyL', 'go'], 'Absent3::go', ['LazyM', 'go']));
show('spread', fn() => several(...[1, ['LazyN', 'go']]));
show('reference', function () { $call = ['LazyO', 'go']; return reference($call); });
show('second', fn() => second(['LazyP', 'go'], ['LazyQ', 'go'], '7'));
show('later type error', fn() => second(['LazyR', 'go'], ['LazyS', 'go'], 'x'));
show('earlier type error', fn() => second(3, ['LazyT', 'go'], 1));
show('too few', fn() => second(['LazyU', 'go']));
show('maybe', fn() => gettype(maybe(['LazyV', 'go'])));
show('reference back', function () { $call = ['LazyW', 'go']; return gettype(backReference($call)); });
show('finally', fn() => gettype(finally_(['LazyX', 'go'])));
show('finally fails', fn() => gettype(finally_(['Absent4', 'go'])));
show('generator', fn() => iterator_to_array(generated(['LazyY', 'go'])));
show('new', fn() => get_class(new Uses(['LazyZ', 'go'])));
show('new fails', fn() => get_class(new Uses(['Absent5', 'go'])));
show('parent', fn() => get_class(new Child(['Lazy1', 'go'])));
show('method', fn() => gettype((new Uses('strlen'))->method(['Lazy2', 'go'])));
show('static', fn() => Uses::fixed(['Lazy3', 'go']));
show('invoke', fn() => (new Uses('strlen'))(['Lazy4', 'go']));
show('magic', fn() => (new Uses('strlen'))->anything(['Lazy5', 'go']));
show('closure', fn() => (function (callable $call) { return 'closure'; })(['Lazy6', 'go']));
show('callback', fn() => array_map('one', [['Lazy7', 'go'], 'Lazy8::go']));
show('call_user_func', fn() => call_user_func('one', ['Lazy9', 'go']));
show('reflection', fn() => (new ReflectionFunction('one'))->invoke(['Lazy10', 'go']));
show('text', fn() => text(new Uses('strlen'), ['Lazy11', 'go'], new Uses('strlen')));
show('odd shapes', fn() => [is_callable(['Lazy12']), one([1, 'go'])]);
show('odd method', fn() => one(['Lazy13', 3]));
show('odd keys', fn() => one([1 => 'Lazy14', 2 => 'go']));
show('no method in string', fn() => one('Lazy15'));
show('empty class', fn() => one('::go'));
show('parent method', fn() => one(['Lazy16', 'parent::go']));
class Site {
    public static function relative() { return one('self::none'); }
    public static function through() { return one(['LazyInside', 'hidden']); }
}
show('relative', fn() => Site::relative());
show('from a class', fn() => Site::through());
for ($i = 0; $i < 3; ++$i) {
    show("loop $i", fn() => one(["LazyLoop$i", 'go']));
}
--EXPECT--
array go
    load LazyA0 < one:66 < {closure:file:66}:55 < show:66
"array"
string go
    load LazyB0 < one:67 < {closure:file:67}:55 < show:67
"LazyB0::go"
return array go
    load LazyC0 < back:68 < {closure:file:68}:55 < show:68
"array"
return string go
    load LazyD0 < back:69 < {closure:file:69}:55 < show:69
"string"
array own
    load LazyA1 < one:66 < {closure:file:66}:55 < show:66
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:66
    {closure:file:66}:55
    show:66
string own
    load LazyB1 < one:67 < {closure:file:67}:55 < show:67
  TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:67
    {closure:file:67}:55
    show:67
return array own
    load LazyC1 < back:68 < {closure:file:68}:55 < show:68
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:68
    {closure:file:68}:55
    show:68
return string own
    load LazyD1 < back:69 < {closure:file:69}:55 < show:69
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:69
    {closure:file:69}:55
    show:69
array hidden
    load LazyA2 < one:66 < {closure:file:66}:55 < show:66
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:66
    {closure:file:66}:55
    show:66
string hidden
    load LazyB2 < one:67 < {closure:file:67}:55 < show:67
  TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:67
    {closure:file:67}:55
    show:67
return array hidden
    load LazyC2 < back:68 < {closure:file:68}:55 < show:68
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:68
    {closure:file:68}:55
    show:68
return string hidden
    load LazyD2 < back:69 < {closure:file:69}:55 < show:69
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:69
    {closure:file:69}:55
    show:69
array guarded
    load LazyA3 < one:66 < {closure:file:66}:55 < show:66
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:66
    {closure:file:66}:55
    show:66
string guarded
    load LazyB3 < one:67 < {closure:file:67}:55 < show:67
  TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:67
    {closure:file:67}:55
    show:67
return array guarded
    load LazyC3 < back:68 < {closure:file:68}:55 < show:68
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:68
    {closure:file:68}:55
    show:68
return string guarded
    load LazyD3 < back:69 < {closure:file:69}:55 < show:69
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:69
    {closure:file:69}:55
    show:69
array missing
    load LazyA4 < one:66 < {closure:file:66}:55 < show:66
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:66
    {closure:file:66}:55
    show:66
string missing
    load LazyB4 < one:67 < {closure:file:67}:55 < show:67
  TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:67
    {closure:file:67}:55
    show:67
return array missing
    load LazyC4 < back:68 < {closure:file:68}:55 < show:68
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:68
    {closure:file:68}:55
    show:68
return string missing
    load LazyD4 < back:69 < {closure:file:69}:55 < show:69
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:69
    {closure:file:69}:55
    show:69
array Absent
    load AbsentA < one:72 < {closure:file:72}:55 < show:72
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:72
    {closure:file:72}:55
    show:72
string Absent
    load AbsentB < one:73 < {closure:file:73}:55 < show:73
  TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:73
    {closure:file:73}:55
    show:73
return array Absent
    load AbsentC < back:74 < {closure:file:74}:55 < show:74
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:74
    {closure:file:74}:55
    show:74
return string Absent
    load AbsentD < back:75 < {closure:file:75}:55 < show:75
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:75
    {closure:file:75}:55
    show:75
array Thrown
    load ThrownA < one:72 < {closure:file:72}:55 < show:72
  LogicException: no ThrownA at 12
    {closure:file:5}:27
    one:72
    {closure:file:72}:55
    show:72
string Thrown
    load ThrownB < one:73 < {closure:file:73}:55 < show:73
  LogicException: no ThrownB at 12
    {closure:file:5}:27
    one:73
    {closure:file:73}:55
    show:73
return array Thrown
    load ThrownC < back:74 < {closure:file:74}:55 < show:74
  TypeError: back(): Return value must be of type callable, array returned at 34
    back:74
    {closure:file:74}:55
    show:74
    previous
return string Thrown
    load ThrownD < back:75 < {closure:file:75}:55 < show:75
  TypeError: back(): Return value must be of type callable, string returned at 34
    back:75
    {closure:file:75}:55
    show:75
    previous
array Magic
    load MagicA < one:72 < {closure:file:72}:55 < show:72
"array"
string Magic
    load MagicB < one:73 < {closure:file:73}:55 < show:73
"MagicB::go"
return array Magic
    load MagicC < back:74 < {closure:file:74}:55 < show:74
"array"
return string Magic
    load MagicD < back:75 < {closure:file:75}:55 < show:75
"string"
array \Lazy_
    load Lazy_A < one:72 < {closure:file:72}:55 < show:72
"array"
string \Lazy_
    load Lazy_B < one:73 < {closure:file:73}:55 < show:73
"\\Lazy_B::go"
return array \Lazy_
    load Lazy_C < back:74 < {closure:file:74}:55 < show:74
"array"
return string \Lazy_
    load Lazy_D < back:75 < {closure:file:75}:55 < show:75
"string"
again
    load Absent1 < one:77 < {closure:file:77}:55 < show:77
  load Absent1 < one:77 < {closure:file:77}:55 < show:77
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:77
    {closure:file:77}:55
    show:77
nullable
    load LazyE < optional:78 < {closure:file:78}:55 < show:78
4
named
    load LazyF < optional:79 < {closure:file:79}:55 < show:79
5
string wins
  "LazyG::go"
array of a union
    load LazyH < either:81 < {closure:file:81}:55 < show:81
["LazyH","go"]
int or callable
    load LazyI < number:82 < {closure:file:82}:55 < show:82
["string","integer"]
int or no callable
    load Absent2 < number:83 < {closure:file:83}:55 < show:83
  TypeError: number(): Argument #1 ($call) must be of type callable|int, string given at 30
    number:83
    {closure:file:83}:55
    show:83
variadic
    load LazyJ < several:84 < {closure:file:84}:55 < show:84
  load LazyK < several:84 < {closure:file:84}:55 < show:84
2
variadic fails
    load LazyL < several:85 < {closure:file:85}:55 < show:85
  load Absent3 < several:85 < {closure:file:85}:55 < show:85
  TypeError: several(): Argument #3 must be of type callable, string given at 31
    several:85
    {closure:file:85}:55
    show:85
spread
    load LazyN < several:86 < {closure:file:86}:55 < show:86
1
reference
    load LazyO < reference:87 < {closure:file:87}:55 < show:87
"reference"
second
    load LazyP < second:88 < {closure:file:88}:55 < show:88
  load LazyQ < second:88 < {closure:file:88}:55 < show:88
7
later type error
    load LazyR < second:89 < {closure:file:89}:55 < show:89
  load LazyS < second:89 < {closure:file:89}:55 < show:89
  TypeError: second(): Argument #3 ($third) must be of type int, string given at 33
    second:89
    {closure:file:89}:55
    show:89
earlier type error
    TypeError: second(): Argument #1 ($first) must be of type callable, int given at 33
    second:90
    {closure:file:90}:55
    show:90
too few
    load LazyU < second:91 < {closure:file:91}:55 < show:91
  ArgumentCountError: Too few arguments to function second(), 1 passed on line 91 and exactly 3 expected at 33
    second:91
    {closure:file:91}:55
    show:91
maybe
    load LazyV < maybe:92 < {closure:file:92}:55 < show:92
"array"
reference back
    load LazyW < backReference:93 < {closure:file:93}:55 < show:93
"array"
finally
    load LazyX < finally_:94 < {closure:file:94}:55 < show:94
  finally
"array"
finally fails
    load Absent4 < finally_:95 < {closure:file:95}:55 < show:95
  finally
  TypeError: finally_(): Return value must be of type callable, array returned at 37
    finally_:95
    {closure:file:95}:55
    show:95
generator
    load LazyY < generated:96 < {closure:file:96}:55 < show:96
[1]
new
    load LazyZ < Uses->__construct:97 < {closure:file:97}:55 < show:97
"Uses"
new fails
    load Absent5 < Uses->__construct:98 < {closure:file:98}:55 < show:98
  TypeError: Uses::__construct(): Argument #1 ($call) must be of type callable, array given at 40
    __construct:98
    {closure:file:98}:55
    show:98
parent
    load Lazy1 < Uses->__construct:47 < Child->__construct:99 < {closure:file:99}:55 < show:99
"Child"
method
    load Lazy2 < Uses->method:100 < {closure:file:100}:55 < show:100
"array"
static
    load Lazy3 < Uses::fixed:101 < {closure:file:101}:55 < show:101
"fixed"
invoke
    load Lazy4 < Uses->__invoke:102 < {closure:file:102}:55 < show:102
"invoked"
magic
    load Lazy5 < one:44 < Uses->__call:103 < {closure:file:103}:55 < show:103
"array"
closure
    load Lazy6 < {closure:{closure:file:104}:104}:104 < {closure:file:104}:55 < show:104
"closure"
callback
    load Lazy7 < one:- < array_map:105 < {closure:file:105}:55 < show:105
  load Lazy8 < one:- < array_map:105 < {closure:file:105}:55 < show:105
["array","Lazy8::go"]
call_user_func
    load Lazy9 < one:106 < {closure:file:106}:55 < show:106
"array"
reflection
    load Lazy10 < one:- < ReflectionFunction->invoke:107 < {closure:file:107}:55 < show:107
"array"
text
    load Lazy11 < text:108 < {closure:file:108}:55 < show:108
"texttext"
odd shapes
    TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:109
    {closure:file:109}:55
    show:109
odd method
    TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:110
    {closure:file:110}:55
    show:110
odd keys
    TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:111
    {closure:file:111}:55
    show:111
no method in string
    TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:112
    {closure:file:112}:55
    show:112
empty class
    TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:113
    {closure:file:113}:55
    show:113
parent method
    load Lazy16 < one:114 < {closure:file:114}:55 < show:114
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:114
    {closure:file:114}:55
    show:114
relative
    TypeError: one(): Argument #1 ($call) must be of type callable, string given at 27
    one:116
    relative:119
    {closure:file:119}:55
    show:119
from a class
    load LazyInside < one:117 < Site::through:120 < {closure:file:120}:55 < show:120
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 27
    one:117
    through:120
    {closure:file:120}:55
    show:120
loop 0
    load LazyLoop0 < one:122 < {closure:file:122}:55 < show:122
"array"
loop 1
    load LazyLoop1 < one:122 < {closure:file:122}:55 < show:122
"array"
loop 2
    load LazyLoop2 < one:122 < {closure:file:122}:55 < show:122
"array"
