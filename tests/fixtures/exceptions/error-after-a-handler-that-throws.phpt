--TEST--
An operator fails on an undefined variable although the error handler throws
--FILE--
<?php
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    throw new Exception($message);
});
$tests = [
    function () { return $a % 0; },
    function () { $zero = 0; return $a % $zero; },
    function () { return 5 % $a; },
    function () { return $a / $b; },
    function () { $i = 5; return $i / $a; },
    function () { $i = 5; $i %= $a; return $i; },
    function () { $i = 5; $i /= $a; return $i; },
    function () { return $a << -1; },
    function () { if ($a % 0) { echo 'set'; } },
    function () { $list = []; return $a * $list; },
    function () { $list = []; return $list - $a; },
    function () { return [] + $a; },
    function () { $list = [1]; $list[$a] += []; return $list; },
    function () { $list = ['x' => 1]; $list['none'] *= []; return $list; },
    function () { $text = 'abc'; $text['1.5'] = ''; },
    function () { $sum = $a + 1; return $sum; },
];
foreach ($tests as $test) {
    try {
        echo json_encode($test());
    } catch (Throwable $error) {
        for (; $error; $error = $error->getPrevious()) {
            echo get_class($error), ': ', $error->getMessage(), ' | ';
        }
    }
    echo "\n";
}
--EXPECT--
<Undefined variable $a> DivisionByZeroError: Modulo by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Modulo by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Modulo by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Division by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Division by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Modulo by zero | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Division by zero | Exception: Undefined variable $a | 
<Undefined variable $a> ArithmeticError: Bit shift by negative number | Exception: Undefined variable $a | 
<Undefined variable $a> DivisionByZeroError: Modulo by zero | Exception: Undefined variable $a | 
<Undefined variable $a> Exception: Undefined variable $a | 
<Undefined variable $a> Exception: Undefined variable $a | 
<Undefined variable $a> Exception: Undefined variable $a | 
<Undefined variable $a> Exception: Undefined variable $a | 
<Undefined array key "none"> Exception: Undefined array key "none" | 
TypeError: Cannot access offset of type string on string | 
<Undefined variable $a> Exception: Undefined variable $a |
