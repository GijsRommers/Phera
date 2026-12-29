--TEST--
Unary native callbacks preserve keys, weak binding, references and row order across reentry
--FILE--
<?php
declare(strict_types=1);

class Label {
    public function __construct(private int $n) {}
    public function __toString(): string {
        echo "convert $this->n\n";
        return implode('-', array_map('strval', [$this->n, true]));
    }
}

set_error_handler(function ($level, $message) {
    echo "$message\n";
    return true;
});
echo json_encode(array_map('strval', ['a' => 'ok', 7 => new Label(2), [], new Label(4), false])), "\n";
restore_error_handler();

$n = 3;
$items = ['x' => &$n, null, 8 => '0', 'y' => [], false];
$kept = array_filter($items, 'is_scalar');
$kept['x']++;
echo $n, ' ', json_encode($kept), "\n";
echo json_encode(array_filter([0, 'abc', ''], 'strlen')), "\n";
echo json_encode(array_filter($items, 'is_string', ARRAY_FILTER_USE_KEY)), "\n";
echo json_encode(array_filter(['a' => 'a', 'b' => 'c'], 'strcmp', ARRAY_FILTER_USE_BOTH)), "\n";

$min = 2;
echo json_encode(array_filter(['a' => 3, 5 => 1, 6 => 4], fn ($x) => $x > $min)), "\n";
echo json_encode(array_map(function ($x) use ($min) {
    return [$x, $min, func_get_args()];
}, [&$n], [5], [6])), "\n";
?>
--EXPECT--
convert 2
Array to string conversion
convert 4
{"a":"ok","7":"2-1","8":"Array","9":"4-1","10":""}
4 {"x":4,"8":"0","9":false}
[0,"abc"]
{"x":4,"y":[]}
{"b":"c"}
{"a":3,"6":4}
[[4,2,[4,5,6]]]
