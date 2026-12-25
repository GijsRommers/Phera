<?php
// Built-ins that call back, while a debugger is connected.
$add = function ($x) {
    $sum = $x + 1;
    return $sum;
};
echo json_encode(array_map($add, [1, 2, 3])), "\n";
echo json_encode(array_filter([1, 2, 3, 4], function ($x) { $odd = $x % 2; return $odd; })), "\n";
$list = [3, 1, 2];
usort($list, function ($a, $b) { $order = $a <=> $b; return $order; });
echo json_encode($list), "\n";
echo array_reduce([1, 2, 3], function ($carry, $x) { $sum = $carry + $x; return $sum; }, 0), "\n";
echo preg_replace_callback('/\d/', function ($m) { $twice = $m[0] * 2; return $twice; }, "a1b2"), "\n";
echo call_user_func('strrev', implode(array_map(fn ($x) => $x . "-", ["a", "b"]))), "\n";

final class Text
{
    public function __toString(): string { return "text"; }
}
echo json_encode(array_map(function (string $x) { $y = $x . "!"; return $y; }, [new Text(), 1, new Text()])), "\n";

final class Loud
{
    public function __destruct() { echo "~"; }
}
echo json_encode(array_map(function ($x) { $loud = new Loud(); return $x; }, [1, 2])), "\n";
try {
    array_map(function ($x) { $x === 2 && throw new Exception("thrown"); return $x; }, [1, 2, 3]);
} catch (Exception $error) {
    echo $error->getMessage(), "\n";
}
