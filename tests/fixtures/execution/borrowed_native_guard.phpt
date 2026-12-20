--TEST--
Borrowed unary built-ins preserve reference reads, warnings, namespace binding and destructor timing
--FILE--
<?php
namespace WindowBinding;

function classify($input) {
    return [is_numeric($input), strtoupper($input), trim($input)];
}
function readAlias(&$input) {
    $old = trim($input);
    $input = strtoupper($input);
    return [$old, $input];
}
function late($value) {
    return trim($value);
}
function warnOnce() {
    return is_numeric($missing);
}
foreach ([" 42 ", "x\0y", " \t", 17] as $input) {
    echo json_encode(classify($input)), "\n";
}
$text = ' test ';
$alias =& $text;
echo json_encode(readAlias($alias)), "|", $text, "\n";
set_error_handler(function ($level, $message) { echo "$message\n"; });
var_dump(warnOnce());
restore_error_handler();
try {
    classify([]);
} catch (\TypeError $e) {
    echo $e->getMessage(), "\n";
}
if (true) {
    function trim($value) { return "shadow:$value"; }
}
echo json_encode(classify(" 12 ")), "|", late(" 12 "), "|", "\n";
class Observer {
    public function __destruct() { echo "drop\n"; }
}
function replace($s) {
    $target = new Observer;
    $target = strtoupper($s);
    echo $target, "\n";
}
replace('after');
--EXPECT--
[true," 42 ","42"]
[false,"X\u0000Y","x\u0000y"]
[false," \t",""]
[true,"17","17"]
["test"," TEST "]| TEST 
Undefined variable $missing
bool(false)
strtoupper(): Argument #1 ($string) must be of type string, array given
[true," 12 ","12"]|shadow: 12 |
drop
AFTER
