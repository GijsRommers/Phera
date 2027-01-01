--TEST--
A loader's frame in traces, for each kind of loader and each way to need a class
--FILE--
<?php
// Who called the loader, with its arguments, and from which line.
function where(): string
{
    $lines = [];
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        $name = ($frame['class'] ?? '') . ($frame['type'] ?? '') . preg_replace('/:.*?(\d+)}/', ':$1}', $frame['function']);
        $lines[] = $name . json_encode($frame['args'] ?? null) . '@' . ($frame['line'] ?? '-');
    }
    return implode(' < ', $lines);
}
function load(string $name): void
{
    echo $name, ': ', where(), "\n";
    eval(match (true) {
        str_starts_with($name, 'I') => "interface $name {}",
        str_starts_with($name, 'T') => "trait $name { public \$t = 1; }",
        str_starts_with($name, 'E') => "enum $name { case One; }",
        default => "class $name { const C = 1; public static \$s = 2; static function f() { return 3; } }",
    });
}
class Loader
{
    static function still(string $name): void { load($name); }
    function method(string $name): void { load($name); }
    function __invoke(string $name): void { load($name); }
    static function __callStatic($method, $arguments) { load(...$arguments); }
}
$loaders = [
    'closure' => function ($name) { load($name); },
    'arrow' => fn ($name) => load($name),
    'function' => 'load',
    'callable' => load(...),
    'static' => 'Loader::still',
    'pair' => ['Loader', 'still'],
    'method' => [new Loader, 'method'],
    'invoke' => new Loader,
];
$number = 0;
foreach ($loaders as $kind => $loader) {
    spl_autoload_register($loader);
    echo "-- $kind\n";
    $name = 'A' . $number++;
    new $name;
    $name = 'A' . $number++;
    echo $name::C, "\n";
    spl_autoload_unregister($loader);
}
spl_autoload_register('load');
function uses(): void
{
    echo "-- uses\n";
    new B1(
        1,
        2
    );
    echo B2::C, B3::$s, B4::f(), "\n";
    B5::$s += 5;
    echo B5::$s, "\n";
    $f = 'B6::f';
    echo $f(), call_user_func('B7::f'), call_user_func(['B8', 'f']), "\n";
    var_dump(class_exists('B10'), is_callable('B11::f'), is_a('B12', 'B13', true), is_subclass_of('B14', 'B15'));
    var_dump(constant('B16::C'), defined('B17::C'), method_exists('B18', 'f'), property_exists('B19', 's'));
    var_dump(unserialize('O:3:"B20":0:{}') instanceof B21);
    var_dump(E1::One, enum_exists('E2'), interface_exists('I1'), trait_exists('T1'));
    try { throw new Exception; } catch (B23 $e) {} catch (Exception) {}
}
uses();
echo "-- declarations\n";
if (true) {
    class One extends B30 {}
    class Two extends B31 implements I30, I31 {}
    class TwoMore extends B31 { use T30, T31; }
    enum Three implements I32 { case X; }
    interface Four extends I33 {}
    $object = new class extends B32 implements I34 {};
    $object = new class { use T32; };
}
function inner($value = B40::C) { return $value; }
echo inner(), "\n";
$generator = (function () { yield new B41; yield B42::C; })();
foreach ($generator as $value) echo json_encode($value), "\n";
$list = [2, 1]; usort($list, function ($a, $b) { return B43::C; });
echo "-- after one in a frame\n";
spl_autoload_unregister('load');
spl_autoload_register(function ($name) { echo "first $name\n"; });
spl_autoload_register('spl_autoload');
spl_autoload_register(function ($name) { echo "does not run\n"; yield 1; });
spl_autoload_register(function (&$name) { echo "reference $name\n"; $name = 'other'; });
spl_autoload_register(['Loader', 'magic']);
function later() { return [new F1, F2::C]; }
echo json_encode(later()), "\n";
echo "-- and one that throws\n";
class Throws { function __call($method, $arguments) { throw new Exception("no $arguments[0]"); } }
spl_autoload_register([new Throws, 'magic'], true, true);
spl_autoload_register(function ($name) { echo "first $name\n"; }, true, true);
function fails() {
    try { return new F3; } catch (Exception $e) {
        foreach ($e->getTrace() as $frame) echo $frame['function'], '@', $frame['line'] ?? '-', ' ';
        return $e->getMessage();
    }
}
echo fails(), "\n", fails(), "\n";
--EXPECTF--
-- closure
A0: load["A0"]@30 < {closure:30}["A0"]@44
A1: load["A1"]@30 < {closure:30}["A1"]@46
1
-- arrow
A2: load["A2"]@31 < {closure:31}["A2"]@44
A3: load["A3"]@31 < {closure:31}["A3"]@46
1
-- function
A4: load["A4"]@44
A5: load["A5"]@46
1
-- callable
A6: load["A6"]@44
A7: load["A7"]@46
1
-- static
A8: load["A8"]@24 < Loader::still["A8"]@44
A9: load["A9"]@24 < Loader::still["A9"]@46
1
-- pair
A10: load["A10"]@24 < Loader::still["A10"]@44
A11: load["A11"]@24 < Loader::still["A11"]@46
1
-- method
A12: load["A12"]@25 < Loader->method["A12"]@44
A13: load["A13"]@25 < Loader->method["A13"]@46
1
-- invoke
A14: load["A14"]@26 < Loader->__invoke["A14"]@44
A15: load["A15"]@26 < Loader->__invoke["A15"]@46
1
-- uses
B1: load["B1"]@53 < uses[]@68
B2: load["B2"]@57 < uses[]@68
1B3: load["B3"]@57 < uses[]@68
2B4: load["B4"]@57 < uses[]@68
3
B5: load["B5"]@58 < uses[]@68
7
B6: load["B6"]@61 < uses[]@68
3B7: load["B7"]@61 < uses[]@68
3B8: load["B8"]@61 < uses[]@68
3
B10: load["B10"]@- < class_exists["B10"]@62 < uses[]@68
B11: load["B11"]@- < is_callable["B11::f"]@62 < uses[]@68
B12: load["B12"]@- < is_a["B12","B13",true]@62 < uses[]@68
B14: load["B14"]@- < is_subclass_of["B14","B15"]@62 < uses[]@68
bool(true)
bool(true)
bool(false)
bool(false)
B16: load["B16"]@- < constant["B16::C"]@63 < uses[]@68
B17: load["B17"]@- < defined["B17::C"]@63 < uses[]@68
B18: load["B18"]@- < method_exists["B18","f"]@63 < uses[]@68
B19: load["B19"]@- < property_exists["B19","s"]@63 < uses[]@68
int(1)
bool(true)
bool(true)
bool(true)
B20: load["B20"]@- < unserialize["O:3:\"B20\":0:{}"]@64 < uses[]@68
bool(false)
E1: load["E1"]@65 < uses[]@68
E2: load["E2"]@- < enum_exists["E2"]@65 < uses[]@68
I1: load["I1"]@- < interface_exists["I1"]@65 < uses[]@68
T1: load["T1"]@- < trait_exists["T1"]@65 < uses[]@68
enum(E1::One)
bool(true)
bool(true)
bool(true)
-- declarations
B30: load["B30"]@71
B31: load["B31"]@72
I30: load["I30"]@72
I31: load["I31"]@72
T30: load["T30"]@73
T31: load["T31"]@73
I32: load["I32"]@74
I33: load["I33"]@75
B32: load["B32"]@76
I34: load["I34"]@76
T32: load["T32"]@77
B40: load["B40"]@79 < inner[]@80
1
B41: load["B41"]@81 < {closure:81}[]@82
{}
B42: load["B42"]@81 < {closure:81}[]@82
1
B43: load["B43"]@83 < {closure:83}[2,1]@- < usort[[2,1],{}]@83
-- after one in a frame
first F1

Warning: {closure:%s:89}(): Argument #1 ($name) must be passed by reference, value given in %s on line 91
reference F1
F1: load["F1"]@27 < Loader::__callStatic["magic",["F1"]]@91 < later[]@92
first F2

Warning: {closure:%s:89}(): Argument #1 ($name) must be passed by reference, value given in %s on line 91
reference F2
F2: load["F2"]@27 < Loader::__callStatic["magic",["F2"]]@91 < later[]@92
[{},1]
-- and one that throws
first F3
__call@98 fails@103 no F3
first F3
__call@98 fails@103 no F3
