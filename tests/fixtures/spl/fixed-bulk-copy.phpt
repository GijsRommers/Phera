--TEST--
SplFixedArray copies values and validates preserved keys
--FILE--
<?php
$n = 7;
$input = [1, &$n, ['v'=>3]];
$a = SplFixedArray::fromArray($input);
$n = 9;
$input[2]['v'] = 4;
echo json_encode([$input, $a->toArray()]), "\n";
foreach ([[2 => 3, 5 => 8], [2 => 5, 0 => 2], [-1 => 3], ['x'=>5], [], [PHP_INT_MAX=>1]] as $source) {
    foreach ([true, false] as $keep) {
        try {
            $a = SplFixedArray::fromArray($source, $keep);
            echo json_encode($a->toArray()), "\n";
        } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}
--EXPECT--
[[1,9,{"v":4}],[1,7,{"v":3}]]
[null,null,3,null,null,8]
[3,8]
[2,null,5]
[5,2]
InvalidArgumentException: array must contain only positive integer keys
[3]
InvalidArgumentException: array must contain only positive integer keys
[5]
[]
[]
InvalidArgumentException: integer overflow detected
[1]
