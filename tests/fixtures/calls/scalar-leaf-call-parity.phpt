--TEST--
Scalar leaf calls preserve default binding, ordered array_map keys and fallback traces
--FILE--
<?php
declare(strict_types=1);

function sum_values(int $a, int $b): int { return $a + $b; }
function increment($value) { return $value + $value; }
function defaults(int $step = 3, ?string $unit = null, float $weight = 2): array {
    return [$step, $unit, $weight, func_get_args()];
}
class Measurement {
    public function __construct(private float $value) {}
    public function area(): float { return $this->square($this->value); }
    private function square(float $value): float { return $value * $value; }
}

echo sum_values(2, 3), "\n";
echo json_encode(defaults(unit: "m"), JSON_PRESERVE_ZERO_FRACTION), "\n";
echo (new Measurement(2.5))->area(), "\n";
$offset = 7;
$sum = static fn($value) => $value + $offset;
$offset = 10;
echo $sum(2), "\n";
echo json_encode(array_map($sum, ["first" => 1, 4 => 2, "last" => 3])), "\n";
echo json_encode(array_map("increment", [2, 4])), "\n";
echo json_encode(array_map($sum, [2, "3", 4])), "\n";

$byRef = function ($value) use (&$offset) { return $value + $offset; };
echo $byRef(1), "\n";
$offset = 20;
echo json_encode(array_map($byRef, [1, 2])), "\n";

$divide = static fn($value) => $value % $offset;
try {
    array_map($divide, [4, 3, []]);
} catch (TypeError $error) {
    $trace = $error->getTrace();
    echo get_class($error), " ", $trace[1]['function'], "\n";
}
try {
    sum_values(PHP_INT_MAX, 1);
} catch (TypeError $error) {
    echo get_class($error), "\n";
}
--EXPECT--
5
[3,"m",2.0,[3,"m"]]
6.25
9
{"first":8,"4":9,"last":10}
[4,8]
[9,10,11]
11
[21,22]
TypeError array_map
TypeError
