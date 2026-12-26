--TEST--
What a subject was computed from is destroyed before the subject is used
--FILE--
<?php
class D {
    function __construct(public $id) {}
    function __destruct() { echo "~{$this->id} "; }
}
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    return true;
});
$cases = [
    'destructuring' => function () { [$key => $value] = (1 === new D(1)); },
    'two objects' => function () { [$key => $value] = (new D(1) == new D(2)); },
    'nested' => function () { $x = [$key => $value] = (1 === new D(1)); },
    'array element' => function () { [$value] = [(1 === new D(1))]; echo 'next '; },
    'foreach' => function () { foreach ((1 === new D(1)) as $value) {} },
    'switch' => function () { switch (1 === new D(1)) { case $key: echo 'case '; } },
    'match' => function () { echo match (1 === new D(1)) { $key, false => 'arm ' }; },
    'offset' => function () { return (1 === new D(1))[$key]; },
    'property' => function () { return (1 === new D(1))->{$key}; },
];
foreach ($cases as $name => $case) {
    echo $name, ': ';
    $case();
    echo "\n";
}
--EXPECT--
destructuring: ~1 <Undefined variable $key> <Cannot use bool as array> 
two objects: ~1 ~2 <Undefined variable $key> <Cannot use bool as array> 
nested: ~1 <Undefined variable $key> <Cannot use bool as array> 
array element: ~1 next 
foreach: ~1 <foreach() argument must be of type array|object, false given> 
switch: ~1 <Undefined variable $key> case 
match: ~1 <Undefined variable $key> arm 
offset: ~1 <Undefined variable $key> <Trying to access array offset on false> 
property: ~1 <Undefined variable $key> <Attempt to read property "" on false>
