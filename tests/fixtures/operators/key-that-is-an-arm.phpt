--TEST--
A key that is an arm of a conditional is read before the variable with the brackets
--FILE--
<?php
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    return true;
});
$cases = [
    '$w[$u]' => function () { return $w[$u]; },
    '$w[$x ?? $u]' => function () { return $w[$x ?? $u]; },
    '$w[$x ?: $u]' => function () { return $w[$x ?: $u]; },
    '$w[$x ? 1 : $u]' => function () { return $w[$x ? 1 : $u]; },
    '$w[$x ? $u : $v]' => function () { return $w[$x ? $u : $v]; },
    '$w[match(1) { 1 => $u }]' => function () { return $w[match (1) { 1 => $u }]; },
    '$w[$x ?? $u][$z]' => function () { return $w[$x ?? $u][$z]; },
    '$w[$u][$x ?? $z]' => function () { return $w[$u][$x ?? $z]; },
    'foreach' => function () { foreach ($w[$x ?? $u] as $value) {} },
];
foreach ($cases as $name => $case) {
    echo $name, ': ';
    $case();
    echo "\n";
}
--EXPECT--
$w[$u]: <Undefined variable $w> <Undefined variable $u> <Trying to access array offset on null> 
$w[$x ?? $u]: <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> 
$w[$x ?: $u]: <Undefined variable $x> <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> 
$w[$x ? 1 : $u]: <Undefined variable $x> <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> 
$w[$x ? $u : $v]: <Undefined variable $x> <Undefined variable $v> <Undefined variable $w> <Trying to access array offset on null> 
$w[match(1) { 1 => $u }]: <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> 
$w[$x ?? $u][$z]: <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> <Undefined variable $z> <Trying to access array offset on null> 
$w[$u][$x ?? $z]: <Undefined variable $z> <Undefined variable $w> <Undefined variable $u> <Trying to access array offset on null> <Trying to access array offset on null> 
foreach: <Undefined variable $u> <Undefined variable $w> <Trying to access array offset on null> <foreach() argument must be of type array|object, null given>
