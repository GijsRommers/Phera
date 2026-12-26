--TEST--
A default before a required parameter is not used
--FILE--
<?php
set_error_handler(function ($number, $message) {
    echo "[$number] $message\n";
    return true;
});
eval('function plain($a = 1, $b) { return [$a, $b]; }');
eval('function nullable(int $a = null, $b) { return [$a, $b]; }');
eval('function explicit(?int $a = null, $b) {}');
eval('function untyped($a = null, $b) {}');
eval('function mixed_type(mixed $a = null, $b) {}');
eval('function several($a = 1, $b = 2, $c, $d = 3) { return [$a, $b, $c, $d]; }');
eval('function constant_null(int $a = NULL, $b) {}');
eval('function rest($a = 1, ...$b) { return [$a, $b]; }');
eval('class Shape { function area(array $a = [], $b) {} static function make($a = 1, $b, $c = 2) { return [$a, $b, $c]; } }');
eval('class Promoted { function __construct(public $a = 1, public $b) {} }');
eval('$closure = function ($a = 1, $b) {}; $short = fn($a = 1, $b) => 1;');
eval('interface Contract { function run($a = 1, $b); }');

$calls = [
    'plain(1, 2)', 'plain(b: 2)', 'plain(1)', 'plain()', 'nullable(b: 1)', 'nullable(null, 1)',
    'several(c: 1)', 'several(1, c: 1)', 'several(1, 2, 3)', 'several(1, 2, c: 3)', 'rest()', 'rest(b: 1)',
    'Shape::make(b: 1)', 'Shape::make(1, 2)', '(new Shape)->area(b: 1)', 'new Promoted(b: 1)',
];
foreach ($calls as $call) {
    echo $call, ': ';
    try {
        echo json_encode(eval("return $call;")), "\n";
    } catch (ArgumentCountError $error) {
        echo $error->getMessage(), "\n";
    }
}
foreach (['plain', 'nullable', 'several'] as $name) {
    $function = new ReflectionFunction($name);
    echo $name, ' requires ', $function->getNumberOfRequiredParameters(), "\n";
    foreach ($function->getParameters() as $parameter) {
        echo '  ', $parameter, ' ', json_encode([
            $parameter->isOptional(),
            $parameter->isDefaultValueAvailable(),
            $parameter->allowsNull(),
        ]), "\n";
    }
}
--EXPECTF--
[8192] plain(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] nullable(): Implicitly marking parameter $a as nullable is deprecated, the explicit nullable type must be used instead
[8192] explicit(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] untyped(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] mixed_type(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] several(): Optional parameter $a declared before required parameter $c is implicitly treated as a required parameter
[8192] several(): Optional parameter $b declared before required parameter $c is implicitly treated as a required parameter
[8192] constant_null(): Implicitly marking parameter $a as nullable is deprecated, the explicit nullable type must be used instead
[8192] Shape::area(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] Shape::make(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] Promoted::__construct(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] {closure:%s(16) : eval()'d code:1}(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] {closure:%s(16) : eval()'d code:1}(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
[8192] Contract::run(): Optional parameter $a declared before required parameter $b is implicitly treated as a required parameter
plain(1, 2): [1,2]
plain(b: 2): plain(): Argument #1 ($a) not passed
plain(1): Too few arguments to function plain(), 1 passed in %s(27) : eval()'d code on line 1 and exactly 2 expected
plain(): Too few arguments to function plain(), 0 passed in %s(27) : eval()'d code on line 1 and exactly 2 expected
nullable(b: 1): nullable(): Argument #1 ($a) not passed
nullable(null, 1): [null,1]
several(c: 1): several(): Argument #1 ($a) not passed
several(1, c: 1): several(): Argument #2 ($b) not passed
several(1, 2, 3): [1,2,3,3]
several(1, 2, c: 3): [1,2,3,3]
rest(): [1,[]]
rest(b: 1): [1,{"b":1}]
Shape::make(b: 1): Shape::make(): Argument #1 ($a) not passed
Shape::make(1, 2): [1,2,2]
(new Shape)->area(b: 1): Shape::area(): Argument #1 ($a) not passed
new Promoted(b: 1): Promoted::__construct(): Argument #1 ($a) not passed
plain requires 2
  Parameter #0 [ <required> $a ] [false,false,true]
  Parameter #1 [ <required> $b ] [false,false,true]
nullable requires 2
  Parameter #0 [ <required> ?int $a ] [false,false,true]
  Parameter #1 [ <required> $b ] [false,false,true]
several requires 3
  Parameter #0 [ <required> $a ] [false,false,true]
  Parameter #1 [ <required> $b ] [false,false,true]
  Parameter #2 [ <required> $c ] [false,false,true]
  Parameter #3 [ <optional> $d = 3 ] [true,true,true]
