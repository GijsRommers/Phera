--TEST--
Constant arrays preserve keys, COW and diagnostics through short-circuit expressions
--FILE--
<?php
function literal(): array {
    return ['-5' => 'negative', 'after', '0' => ['x' => [-0.0]], '01' => 'leading',
        '9223372036854775808' => 'overflow', 0 => ['x' => [-0.0, 0.0]], 'append'];
}
$a = literal();
$a[0]['x'][] = 42;
$a[] = 'new';
echo json_encode($a, JSON_PRESERVE_ZERO_FRACTION), "\n";
echo json_encode(literal(), JSON_PRESERVE_ZERO_FRACTION), "\n";
try {
    $bad = ['9223372036854775807' => 'occupied', 'next'];
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
set_error_handler(static function (int $level, string $message, string $file, int $line) {
    echo "$line $message\n";
});
function skippedKeyConversions(): array {
    return [1.5 => 'float', true => 'bool', null => 'null'];
}
echo json_encode(skippedKeyConversions()), "\n";
class Reader {
    private array $items = ['g' => ['x' => 42]];
    function get(string $group, string $key) {
        return $this->items[$group][$key] ?? 9;
    }
    function undefined(string $key) {
        return $this->items[$missing][$key] ?? 9;
    }
}
$r = new Reader;
var_dump($r->get('g', 'x'), $r->get('g', 'y'), $r->undefined('x'));
function flag(string $label, bool $value): bool {
    echo "$label\n";
    return $value;
}
var_dump(flag('left', false) && flag('never', true));
var_dump(flag('left', true) || flag('never', false));
var_dump(flag('left', true) and flag('right', false));
var_dump(flag('left', false) or flag('right', true));
var_dump(isset($a[0], $a[2]), isset($a[0]) || isset($a[2]));
var_dump(($missing ?? 0) ?: 7, false ?? 9);
--EXPECT--
{"-5":"negative","-4":"after","0":{"x":[-0.0,0.0,42]},"01":"leading","9223372036854775808":"overflow","1":"append","2":"new"}
{"-5":"negative","-4":"after","0":{"x":[-0.0,0.0]},"01":"leading","9223372036854775808":"overflow","1":"append"}
Cannot add element to the array as the next element is already occupied
20 Implicit conversion from float 1.5 to int loses precision
20 Using null as an array offset is deprecated, use an empty string instead
{"1":"bool","":"null"}
29 Undefined variable $missing
29 Using null as an array offset is deprecated, use an empty string instead
int(42)
int(9)
int(9)
left
bool(false)
left
bool(true)
left
right
bool(false)
left
right
bool(true)
bool(true)
bool(true)
int(7)
bool(false)
