--TEST--
Native scalar loops resume at the failing instruction and preserve PHP call frames
--FILE--
<?php
function spin($start, $n) {
    $s = $start;
    for ($i = 0; $i < $n; ++$i) {
        $s += $i % 7;
    }
    return $s;
}
function crash($n) {
    $s = 0;
    for ($i = 0; $i < $n; ++$i) {
        $s += $i % ($n - $i - 1);
    }
    return $s;
}
class Guard {
    function __construct(public $n) {}
    function __destruct() { echo "drop $this->n\n"; }
}
function check(&$ref) {
    $a = [1, 2];
    $copy = $a;
    $guard = new Guard(1);
    $ref += spin(0, 300000);
    $a[0] = $ref;
    echo "$ref $copy[0] $a[0]\n";
    set_error_handler(function ($severity, $message) {
        echo $message, " ", spin(2, 20), "\n";
        return true;
    });
    $unused = $missing;
    restore_error_handler();
    try { crash(300000); }
    catch (DivisionByZeroError $e) {
        echo $e->getMessage(), " ", $e->getTrace()[0]['function'], "\n";
    }
    echo spin(0.5, 300000), "\n";
}
$x = 9;
$alias =& $x;
check($x);
echo $alias, "\n";
--EXPECT--
900006 1 900006
Undefined variable $missing 59
Modulo by zero crash
899997.5
drop 1
900006
