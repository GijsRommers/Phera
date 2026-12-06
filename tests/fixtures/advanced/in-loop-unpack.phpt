--TEST--
Positional unpacking and whole-spread fallback for named, reference and surplus arguments
--FILE--
<?php
namespace Probe;

function pair(int $a = 0, int $b = 0): string {
    return "$a,$b," . func_num_args();
}
function update(int $delta, int &$target): int {
    return $target += $delta;
}

echo pair(...[]), "\n";
echo pair(...[1]), "\n";
echo pair(1, ...[2]), "\n";
echo pair(...[9 => 1, -3 => 2]), "\n";
$sparse = [1, 0, 2];
unset($sparse[1]);
echo pair(...$sparse), "\n";
echo pair(...[1], ...[2]), "\n";
echo pair(...[1, 2, 3]), "\n";
echo pair(...['b' => 2, 'a' => 1]), "\n";
echo pair(...new \ArrayIterator([1, 2])), "\n";
echo strcasecmp(...['a', 'A']), "\n";

$target = 10;
echo pair(...[1, &$target]), "\n";
echo update(...[3, &$target]), ":", $target, "\n";
$args = [3, 10];
$copy = $args;
echo update(...$args), ":", $args[1], ":", $copy[1], "\n";

foreach ([[1, 'a' => 2], ['a' => 1, 2], 3] as $args) {
    try {
        echo pair(...$args), "\n";
    } catch (\Error $error) {
        echo get_class($error), ": ", $error->getMessage(), "\n";
    }
}
try {
    pair(...[1, []]);
} catch (\TypeError $error) {
    echo strstr($error->getMessage(), ', called in', true), "\n";
}
?>
--EXPECT--
0,0,0
1,0,1
1,2,2
1,2,2
1,2,2
1,2,2
1,2,3
1,2,2
1,2,2
0
1,10,2
13:13
13:13:10
Error: Named parameter $a overwrites previous argument
Error: Cannot use positional argument after named argument during unpacking
TypeError: Only arrays and Traversables can be unpacked, int given
Probe\pair(): Argument #2 ($b) must be of type int, array given
