--TEST--
Packed appends preserve keys after holes, pops, separation and integer overflow
--FILE--
<?php
function appendKeys(array $a) {
    $b = $a;
    $b[] = 'first';
    $b[] = 'second';
    echo json_encode([array_keys($a), array_keys($b)]), "\n";
}

$a = [-5 => 'a', 'b', 'c'];
unset($a[-4]);
appendKeys($a);
$a = [10, 20, 30];
unset($a[2]);
array_pop($a);
appendKeys($a);
$a = [-2 => 'a'];
array_pop($a);
appendKeys($a);
$a = [PHP_INT_MAX - 1 => 'end'];
$a[] = 'max';
try {
    $a[] = 'overflow';
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
unset($a[PHP_INT_MAX]);
$a[] = 'again';
echo json_encode($a), "\n";

$a = [10, 20, 30];
$alias =& $a[2];
array_pop($a);
$a[] = 40;
$alias = 50;
echo json_encode([$a, $alias]), "\n";
--EXPECT--
[[-5,-3],[-5,-3,-2,-1]]
[[0],[0,3,4]]
[[],[-2,-1]]
Cannot add element to the array as the next element is already occupied
{"9223372036854775806":"end","9223372036854775807":"again"}
[[10,20,40],50]
