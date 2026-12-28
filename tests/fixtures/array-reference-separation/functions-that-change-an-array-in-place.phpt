--TEST--
Functions that change an array in place keep its references
--FILE--
<?php
// A function that changes an array in place keeps its references, also those that nothing else holds. In a shared array they end.
class Text { function __construct(public $text) {} function __toString() { return $this->text; } }
$functions = [
    'array_multisort' => function (&$a) { array_multisort($a); },
    'array_multisort, two' => function (&$a) { $keys = [3, 1, 2]; array_multisort($keys, $a); },
    'sort' => function (&$a) { sort($a); },
    'rsort' => function (&$a) { rsort($a); },
    'asort' => function (&$a) { asort($a); },
    'ksort' => function (&$a) { ksort($a); },
    'natsort' => function (&$a) { natsort($a); },
    'usort' => function (&$a) { usort($a, fn($x, $y) => $x <=> $y); },
    'shuffle' => function (&$a) { mt_srand(3); shuffle($a); },
    'array_unshift' => function (&$a) { array_unshift($a, 1); array_shift($a); },
];
$starts = ['integers' => [3, 1, 2], 'mixed' => [3, '1', 2.5], 'objects' => [new Text('c'), new Text('a'), new Text('b')]];
$ways = [
    'ended' => function (&$a) { foreach ($a as &$v) {} },
    'ended, shared' => function (&$a, &$other) { foreach ($a as &$v) {} unset($v); $other = $a; },
    'stopped' => function (&$a) { foreach ($a as &$v) { $b = $a; unset($b); break; } },
];
foreach ($functions as $name => $function) {
    foreach ($ways as $way => $make) {
        echo str_pad("$name, $way:", 36);
        foreach ($starts as $a) {
            $other = null;
            $make($a, $other);
            $function($a);
            $padded = array_pad($a, 4, 0);
            foreach ($a as $key => $_) $a[$key] = 'new';
            echo count(array_filter($padded, fn($x) => $x === 'new')), ' ', in_array('new', $other ?? [], true) ? 'other changed ' : '';
        }
        echo "\n";
    }
}
$a = [2, 1]; $x = &$a[0]; unset($x); array_multisort($a);
$b = array_pad($a, 3, 0); $a[1] = 9; echo $b[1], "\n";
$a = [2, 1]; foreach ($a as &$v) {} unset($v); array_multisort($a);
$b = preg_grep('/./', $a); $a[1] = 9; echo $b[1], "\n";
// A warning handler does not hold the array.
set_error_handler(fn() => true);
$a = [2, 1]; foreach ($a as &$v) {} unset($v); array_multisort($a);
$b = array_pad($a, 3, 0); $a[1] = 9; echo $b[1], "\n";
$sort = 'array_multisort';
$a = [2, 1]; foreach ($a as &$v) {} unset($v); $sort($a, SORT_DESC);
$b = array_pad($a, 3, 0); $a[1] = 9; echo $b[1], "\n";
--EXPECT--
array_multisort, ended:             3 3 3 
array_multisort, ended, shared:     0 0 0 
array_multisort, stopped:           1 1 1 
array_multisort, two, ended:        3 3 3 
array_multisort, two, ended, shared:0 0 0 
array_multisort, two, stopped:      1 1 1 
sort, ended:                        3 3 3 
sort, ended, shared:                0 0 0 
sort, stopped:                      1 1 1 
rsort, ended:                       3 3 3 
rsort, ended, shared:               0 0 0 
rsort, stopped:                     1 1 1 
asort, ended:                       3 3 3 
asort, ended, shared:               0 0 0 
asort, stopped:                     1 1 1 
ksort, ended:                       3 3 3 
ksort, ended, shared:               0 0 0 
ksort, stopped:                     1 1 1 
natsort, ended:                     3 3 3 
natsort, ended, shared:             0 0 0 
natsort, stopped:                   1 1 1 
usort, ended:                       0 0 0 
usort, ended, shared:               0 0 0 
usort, stopped:                     0 0 0 
shuffle, ended:                     3 3 3 
shuffle, ended, shared:             0 0 0 
shuffle, stopped:                   1 1 1 
array_unshift, ended:               3 3 3 
array_unshift, ended, shared:       0 0 0 
array_unshift, stopped:             1 1 1 
9
9
9
9
