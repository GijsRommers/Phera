--TEST--
Native array_map callbacks preserve keys, references, type errors and warning reentry
--FILE--
<?php
function mapped($name, $rows) {
    return array_map($name, $rows);
}
function display($values) {
    echo json_encode($values, JSON_THROW_ON_ERROR), "\n";
}
$rows = ['k' => 'aBc', 10 => "a\0b", '08' => 'a'];
foreach (['strtoupper', 'StrTOUpper', '\\strtoupper', 'trim', 'strrev', 'is_int', 'abs'] as $name) {
    $in = $name === 'abs' ? [-1, 0, -2.5] : $rows;
    mapped($name, $in);
    display(mapped($name, $in));
}
$other = 'z';
$rows['last'] =& $other;
display(mapped('strtoupper', $rows));
$other = 'Z';
$copy = mapped('strtoupper', $rows);
$copy['last'] = 'Q';
display([$other, $rows['last'], $copy['last']]);
$other = 'z';
display(mapped('strtoupper', ['one', 42]));
display([$other, $rows['k']]);
function custom_transform($s) { echo "[$s]"; return $s; }
mapped('custom_transform', ['first']);
mapped('custom_transform', ['second']);
echo "\n";
class InMap {
    function __toString() {
        echo implode(',', array_column(debug_backtrace(), 'function')), "\n";
        return 'nested';
    }
}
display(mapped('strtoupper', ['a', new InMap]));
try {
    mapped('strtoupper', ['a', []]);
} catch (TypeError $e) {
    echo $e->getMessage(), "\n", implode(',', array_column($e->getTrace(), 'function')), "\n";
}
mapped('chr', [65, 66]);
set_error_handler(function ($errno, $message) {
    echo $errno, ' ', $message, "\n";
    display(mapped('strtoupper', ['again']));
    return true;
});
display(mapped('chr', [65, 322]));
restore_error_handler();
--EXPECT--
{"k":"ABC","10":"A\u0000B","08":"A"}
{"k":"ABC","10":"A\u0000B","08":"A"}
{"k":"ABC","10":"A\u0000B","08":"A"}
{"k":"aBc","10":"a\u0000b","08":"a"}
{"k":"cBa","10":"b\u0000a","08":"a"}
{"k":false,"10":false,"08":false}
[1,0,2.5]
{"k":"ABC","10":"A\u0000B","08":"A","last":"Z"}
["Z","Z","Q"]
["ONE","42"]
["z","aBc"]
[first][second]
__toString,strtoupper,array_map,mapped
["A","NESTED"]
strtoupper(): Argument #1 ($string) must be of type string, array given
strtoupper,array_map,mapped
8192 chr(): Providing a value not in-between 0 and 255 is deprecated, this is because a byte value must be in the [0, 255] interval. The value used will be constrained using % 256
["AGAIN"]
["A","B"]
