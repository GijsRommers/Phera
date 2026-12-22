--TEST--
Updates of $array[], unset() from an undefined variable, and spreading a non-iterable
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
$cases = [
    '[]++' => function () { $a = [1]; $a[]++; return $a; },
    '[]-- result' => function () { $a = [1]; $r = $a[]++; return [$r, ++$a[], $a]; },
    '[] .=' => function () { $a = [1]; $a[] .= 'x'; return $a; },
    '[][0] .=' => function () { $a = [1]; $a[][0] .= 'x'; return $a; },
    '[z][] .=' => function () { $a = [1]; $a['z'][] .= 'x'; return $a; },
    'null' => function () { $a = null; $a[] .= 'x'; return $a; },
    'false' => function () { $a = false; $a[] .= 'x'; return $a; },
    'int' => function () { $a = 5; $a[] .= 'x'; return $a; },
    'string' => function () { $a = 'abc'; $a[] .= 'x'; return $a; },
    'copy' => function () { $a = [1]; $b = $a; $b[] .= 'x'; return [$a, $b]; },
    'reference' => function () { $a = [1]; $b = &$a; $b[]++; return $a; },
    'full' => function () { $a = [PHP_INT_MAX => 1]; $a[]++; return $a; },
    'unset name' => function () { unset($u->x); return 1; },
    'unset index' => function () { unset($u['k']); return 1; },
    'unset nested' => function () { unset($u['k']['l'], $u->x['k'], $u['k']->x, $u->x->y); return 1; },
    'unset null' => function () { $u = null; unset($u['k'], $u->x['k'], $u['a']['b']); return 1; },
    'spread object' => function () { $o = new stdClass; return [...$o]; },
    'spread int' => function () { $o = 1; return [...$o]; },
];
foreach ($cases as $name => $case) {
    echo "$name: ";
    try { echo json_encode($case()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
--EXPECT--
[]++: [1,1]
[]-- result: [null,1,[1,1,1]]
[] .=: [1,"x"]
[][0] .=: [Undefined array key 0] [1,["x"]]
[z][] .=: [Undefined array key "z"] {"0":1,"z":["x"]}
null: ["x"]
false: [Automatic conversion of false to array is deprecated] ["x"]
int: Error Cannot use a scalar value as an array
string: Error [] operator not supported for strings
copy: [[1],[1,"x"]]
reference: [1,1]
full: Error Cannot add element to the array as the next element is already occupied
unset name: 1
unset index: [Undefined variable $u] 1
unset nested: [Undefined variable $u] [Undefined variable $u] [Undefined variable $u] [Undefined variable $u] 1
unset null: 1
spread object: TypeError Only arrays and Traversables can be unpacked, stdClass given
spread int: Error Only arrays and Traversables can be unpacked, int given
