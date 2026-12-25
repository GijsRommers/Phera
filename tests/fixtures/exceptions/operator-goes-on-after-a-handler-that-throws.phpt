--TEST--
Where a compound assignment stops when the error handler throws
--FILE--
<?php
set_error_handler(function ($level, $message) {
    global $countdown;
    echo "<$message> ";
    if (--$countdown === 0) {
        throw new Exception($message);
    }
    return true;
});
$cases = [
    'array' => function () { $w['k'] %= false; },
    'array and operand' => function () { $w['k'] %= $u; },
    'the array itself' => function () { $w['k'] %= $w; },
    'operand' => function () { $a = ['k' => 1]; $a['k'] %= $u; },
    'key' => function () { $a = [1]; $a[$z] %= $u; },
    'append' => function () { $w[] %= $u; },
    'property' => function () { $o = (object) []; $o->x %= 0; },
    'variable' => function () { $w %= 0; },
    'float' => function () { return 1.5 % $u; },
    'int' => function () { return 1 % $u; },
];
for ($from = 1; $from <= 3; $from++) {
    foreach ($cases as $name => $case) {
        $countdown = $from;
        echo "$from $name: ";
        try {
            $case();
        } catch (Throwable $e) {
            for (; $e; $e = $e->getPrevious()) {
                echo get_class($e), '(', $e->getMessage(), ') ';
            }
        }
        echo "\n";
    }
}
--EXPECT--
1 array: <Undefined variable $w> Exception(Undefined variable $w) 
1 array and operand: <Undefined variable $w> Exception(Undefined variable $w) 
1 the array itself: <Undefined variable $w> Exception(Undefined variable $w) 
1 operand: <Undefined variable $u> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $u) 
1 key: <Undefined variable $z> Exception(Undefined variable $z) 
1 append: <Undefined variable $w> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $w) 
1 property: <Undefined property: stdClass::$x> DivisionByZeroError(Modulo by zero) Exception(Undefined property: stdClass::$x) 
1 variable: <Undefined variable $w> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $w) 
1 float: <Undefined variable $u> Exception(Undefined variable $u) 
1 int: <Undefined variable $u> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $u) 
2 array: <Undefined variable $w> <Undefined array key "k"> Exception(Undefined array key "k") 
2 array and operand: <Undefined variable $w> <Undefined array key "k"> Exception(Undefined array key "k") 
2 the array itself: <Undefined variable $w> <Undefined variable $w> Exception(Undefined variable $w) 
2 operand: <Undefined variable $u> DivisionByZeroError(Modulo by zero) 
2 key: <Undefined variable $z> <Using null as an array offset is deprecated, use an empty string instead> Exception(Using null as an array offset is deprecated, use an empty string instead) 
2 append: <Undefined variable $w> <Undefined variable $u> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $u) 
2 property: <Undefined property: stdClass::$x> DivisionByZeroError(Modulo by zero) 
2 variable: <Undefined variable $w> DivisionByZeroError(Modulo by zero) 
2 float: <Undefined variable $u> <Implicit conversion from float 1.5 to int loses precision> Exception(Implicit conversion from float 1.5 to int loses precision) 
2 int: <Undefined variable $u> DivisionByZeroError(Modulo by zero) 
3 array: <Undefined variable $w> <Undefined array key "k"> DivisionByZeroError(Modulo by zero) 
3 array and operand: <Undefined variable $w> <Undefined array key "k"> <Undefined variable $u> DivisionByZeroError(Modulo by zero) Exception(Undefined variable $u) 
3 the array itself: <Undefined variable $w> <Undefined variable $w> <Undefined array key "k"> Exception(Undefined array key "k") 
3 operand: <Undefined variable $u> DivisionByZeroError(Modulo by zero) 
3 key: <Undefined variable $z> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> Exception(Undefined array key "") 
3 append: <Undefined variable $w> <Undefined variable $u> DivisionByZeroError(Modulo by zero) 
3 property: <Undefined property: stdClass::$x> DivisionByZeroError(Modulo by zero) 
3 variable: <Undefined variable $w> DivisionByZeroError(Modulo by zero) 
3 float: <Undefined variable $u> <Implicit conversion from float 1.5 to int loses precision> DivisionByZeroError(Modulo by zero) 
3 int: <Undefined variable $u> DivisionByZeroError(Modulo by zero)
