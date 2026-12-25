--TEST--
A compound assignment to an element of an array uses the array from before it
--FILE--
<?php
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    return true;
});
$cases = [
    'undefined, |=' => function () { $u[1] |= $u; return $u; },
    'undefined, .=' => function () { $u[1] .= $u; return $u; },
    'undefined, two keys' => function () { $u[1][2] .= $u; return $u; },
    'null' => function () { $u = null; $u[1] |= $u; return $u; },
    'false' => function () { $u = false; $u[1] .= $u; return $u; },
    'array' => function () { $u = [1 => [3]]; $u[1] += $u; return $u; },
    'reference' => function () { $u = null; $v = &$u; $u[1] .= $v; return $u; },
    'other variable' => function () { $u[1] .= $v; return $u; },
    'append' => function () { $u = []; $u[] .= $u; return $u; },
];
foreach ($cases as $name => $case) {
    echo $name, ': ', json_encode($case()), "\n";
}
--EXPECT--
undefined, |=: <Undefined variable $u> <Undefined variable $u> <Undefined array key 1> {"1":0}
undefined, .=: <Undefined variable $u> <Undefined variable $u> <Undefined array key 1> {"1":""}
undefined, two keys: <Undefined variable $u> <Undefined variable $u> <Undefined array key 1> <Undefined array key 2> {"1":{"2":""}}
null: <Undefined array key 1> {"1":0}
false: <Automatic conversion of false to array is deprecated> <Undefined array key 1> {"1":""}
array: {"1":[3,[3]]}
reference: <Undefined array key 1> <Array to string conversion> {"1":"Array"}
other variable: <Undefined variable $u> <Undefined array key 1> <Undefined variable $v> {"1":""}
append: <Array to string conversion> ["Array"]
