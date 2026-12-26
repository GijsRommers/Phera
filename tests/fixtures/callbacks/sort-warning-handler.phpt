--TEST--
Comparison result warnings run before a user sort publishes the sorted array
--FILE--
<?php
set_error_handler(function ($level, $message) use (&$a) {
    echo $message, " ", json_encode($a), "\n";
    throw new Exception('handler');
});
foreach (['uasort', 'uksort', 'usort'] as $sort) {
    foreach ([['a' => 4, 'b' => 2], [3, 2, 1]] as $a) {
        try {
            $sort($a, function ($x, $y) {
                echo "$x/$y ";
                return new stdClass;
            });
        } catch (Exception $e) {
            echo $e->getMessage(), " ", json_encode($a), "\n";
        }
    }
}
restore_error_handler();
$a = [2, 1];
set_error_handler(function () use (&$a) {
    echo json_encode($a), "\n";
    $a = [9];
});
usort($a, fn($x, $y) => new stdClass);
echo json_encode($a), "\n";
--EXPECT--
4/2 Object of class stdClass could not be converted to int {"a":4,"b":2}
handler {"b":2,"a":4}
3/2 Object of class stdClass could not be converted to int [3,2,1]
handler {"1":2,"0":3,"2":1}
a/b Object of class stdClass could not be converted to int {"a":4,"b":2}
handler {"b":2,"a":4}
0/1 Object of class stdClass could not be converted to int [3,2,1]
handler {"1":2,"0":3,"2":1}
4/2 Object of class stdClass could not be converted to int {"a":4,"b":2}
handler [2,4]
3/2 Object of class stdClass could not be converted to int [3,2,1]
handler [2,3,1]
[2,1]
[1,2]
