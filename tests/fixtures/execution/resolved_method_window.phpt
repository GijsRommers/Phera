--TEST--
Resolved method windows preserve argument order, defaults, binding and type errors
--FILE--
<?php
class FirstWindow {
    public function read(int $first = 4, int $second = 2, int $third = 1): int {
        return $first * 100 + $second * 10 + $third;
    }
}
class SecondWindow {
    public function read(int $first, int $second): string {
        return "[$second,$first]";
    }
}
class RefWindow {
    public function read(&$first, $second) {
        $first += $second;
        return $first;
    }
}
function invokeWindow($object, $first, $second) {
    $result = $object->read($second, $first);
    echo "$result/$first/$second\n";
}
$a = new FirstWindow;
$b = new SecondWindow;
foreach ([$a, $a, $b, $a, $b, new RefWindow, $a] as $object) {
    invokeWindow($object, 7, 3);
}
invokeWindow($a, "5", "9");
try {
    invokeWindow($a, [], 1);
} catch (TypeError $e) {
    echo get_class($e), "\n";
}
for ($i = 0; $i < 3; ++$i) {
    $j = $i + 1;
    $ref =& $j;
    echo $a->read(), " ", $a->read($i), " ", $a->read($ref, $ref), " ",
        $a->read($ref, $i, $j), "\n";
    unset($ref);
}
foreach ([$a, $a, $b, $b] as $object) {
    try {
        echo $object->read(), "\n";
    } catch (ArgumentCountError $e) {
        echo get_class($e), "\n";
    }
}
--EXPECT--
371/7/3
371/7/3
[7,3]/7/3
371/7/3
[7,3]/7/3
10/7/10
371/7/3
951/5/9
TypeError
421 21 111 101
421 121 221 212
421 221 331 323
421
421
ArgumentCountError
ArgumentCountError
