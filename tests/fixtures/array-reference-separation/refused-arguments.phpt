--TEST--
A call that refuses an argument has separated the arrays before it
--FILE--
<?php
// PHP makes the array its own while it reads the arguments, for the functions below. After that nothing done to $list reaches $copy.
$calls = [
    'array_multisort, sizes' => function (&$a) { array_multisort($a, [1]); },
    'array_multisort, flag' => function (&$a) { array_multisort($a, SORT_ASC, SORT_ASC); },
    'array_multisort, type' => function (&$a) { array_multisort($a, 'x'); },
    'array_multisort, second' => function (&$a) { $keys = [1, 2]; array_multisort($keys, $a); },
    'array_splice' => function (&$a) { array_splice($a, 'x'); },
    'array_splice, length' => function (&$a) { array_splice($a, 0, []); },
    'array_walk' => function (&$a) { array_walk($a, 'no such function'); },
    'array_walk_recursive' => function (&$a) { array_walk_recursive($a, 'no such function'); },
    'usort' => function (&$a) { usort($a, 'no such function'); },
];
foreach (['sort', 'rsort', 'asort', 'arsort', 'ksort', 'krsort'] as $sort) $calls[$sort] = function (&$a) use ($sort) { $sort($a, []); };
foreach ([null, fn() => true] as $handler) {
    set_error_handler($handler);
    foreach ($calls as $name => $call) {
        $list = [3, 1, 2]; foreach ($list as &$v) {} unset($v);
        $copy = $list;
        try { $call($list); echo 'no error '; } catch (Error $e) {}
        $rows = array_map(null, $list, $list);
        $list[0] = 9;
        echo str_pad("$name:", 25), json_encode($copy), "\n";
    }
}
$list = [3, 1, 2]; foreach ($list as &$v) {} unset($v);
$copy = $list; array_multisort($copy, $list);
$padded = array_pad($list, 4, 0); $list[0] = 9; echo json_encode([$copy, $padded]), "\n";
--EXPECT--
array_multisort, sizes:  [3,1,2]
array_multisort, flag:   [3,1,2]
array_multisort, type:   [3,1,2]
array_multisort, second: [3,1,2]
array_splice:            [3,1,2]
array_splice, length:    [3,1,2]
array_walk:              [3,1,2]
array_walk_recursive:    [3,1,2]
usort:                   [9,1,2]
sort:                    [3,1,2]
rsort:                   [3,1,2]
asort:                   [3,1,2]
arsort:                  [3,1,2]
ksort:                   [3,1,2]
krsort:                  [3,1,2]
array_multisort, sizes:  [3,1,2]
array_multisort, flag:   [3,1,2]
array_multisort, type:   [3,1,2]
array_multisort, second: [3,1,2]
array_splice:            [3,1,2]
array_splice, length:    [3,1,2]
array_walk:              [3,1,2]
array_walk_recursive:    [3,1,2]
usort:                   [9,1,2]
sort:                    [3,1,2]
rsort:                   [3,1,2]
asort:                   [3,1,2]
arsort:                  [3,1,2]
ksort:                   [3,1,2]
krsort:                  [3,1,2]
[[1,2,3],[9,2,3,0]]
