--TEST--
Counted arrays keep namespace binding, references, filters and live results
--FILE--
<?php
namespace Counts {
    function sizes($values) {
        return [count(array_keys($values)), sizeof(array_values($values)),
                count(array_keys($values, '03', true)), count($saved = array_keys($values)), $saved];
    }
    $number = 3;
    $row = [2 => &$number, 'a' => '03', 17 => 'id'];
    echo json_encode(sizes($row)), "\n";
    echo json_encode(sizes([])), "\n";
    foreach (['3', '03', " \t+3.0e0\r", '0x3', INF, NAN, 'id', 'absent'] as $value) {
        $allowed = [3, '03', 'id', INF, NAN];
        echo (int) \is_numeric($value), (int) \in_array($value, $allowed),
             (int) \in_array($value, $allowed, true), "\n";
    }
    $allowed = [&$number, 'word'];
    var_dump(\in_array('3', $allowed), \in_array('3', $allowed, true));
    $number = 4;
    var_dump(\in_array('3', $allowed));
}
namespace Custom {
    function count($arg) { echo "custom count\n"; return $arg[0]; }
    function array_keys($arg) { echo "custom keys\n"; return [42]; }
    echo count(array_keys(['a' => 7])), "\n";
    echo count(\array_keys(['a' => 7])), "\n";
    echo \count(array_keys([])), "\n";
}
--EXPECT--
[3,3,1,3,[2,"a",17]]
[0,0,0,0,[]]
110
111
110
000
111
100
011
000
bool(true)
bool(false)
bool(false)
custom keys
custom count
42
custom count
a
custom keys
1
