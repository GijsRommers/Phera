--TEST--
Writing into a string offset, and the keys that name one
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
class Box { public $text = 'abc'; }
$cases = [
    'nested index' => function () { $s = 'abc'; $s[1][0] = 'Z'; return $s; },
    'nested append' => function () { $s = 'abc'; $s[1][] = 'Z'; return $s; },
    'nested property' => function () { $s = 'abc'; $s[1]->x = 'Z'; return $s; },
    'three levels' => function () { $s = 'abc'; $s[1][2][3] = 'Z'; return $s; },
    'converted key' => function () { $s = 'abc'; $s[null][0] = 'Z'; return $s; },
    'in an array' => function () { $a = ['s' => 'abc']; $a['s'][1][0] = 'Z'; return $a; },
    'in a property' => function () { $o = new Box; $o->text[1][0] = 'Z'; return $o->text; },
    'list target' => function () { $s = 'abc'; [$s[1][0], $b] = [1, 2]; return $s; },
    'foreach target' => function () { $s = 'abc'; foreach ([1] as $s[1][0]); return $s; },
    'nested reference' => function () { $s = 'abc'; $r = &$s[1][0]; return $s; },
    'property reference' => function () { $s = 'abc'; $r = &$s[1]->x; return $s; },
    'property reference, no key' => function () { $s = 'abc'; $r = &$s['w']->x; return $s; },
    'appended reference' => function () { $s = 'abc'; $r = &$s[]; return $s; },
    'reference' => function () { $s = 'abc'; $r = &$s['1x']; return $s; },
    'nested unset' => function () { $s = 'abc'; unset($s[1][0]); return $s; },
    'property unset' => function () { $s = 'abc'; unset($s[1]->x); return $s; },
    'unset' => function () { $s = 'abc'; unset($s['x']); return $s; },
    'nested ??=' => function () { $s = 'abc'; $s[7][0] ??= 'Z'; return $s; },
    'assign-op' => function () { $s = 'abc'; $s[1] .= 'Z'; return $s; },
    'increment' => function () { $s = 'abc'; $s[1]++; return $s; },
    'assign-op, no key' => function () { $s = 'abc'; $s['x'] .= 'Z'; return $s; },
    'nested increment' => function () { $o = new Box; $o->text[1][0]++; return $o->text; },
    'property increment' => function () { $s = 'abc'; $s[1]->x++; return $s; },
    'append' => function () { $s = 'abc'; $s[] = 'Z'; return $s; },
    'append-op' => function () { $o = new Box; $o->text[] .= 'Z'; return $o->text; },
    'negative' => function () { $s = 'abc'; $s[-9] = 'Z'; return $s; },
    'numeric keys' => function () { $s = 'abc'; $s['01'] = 'x'; $s['+2'] = 'y'; $s['0 '] = 'z'; return $s; },
    'float key' => function () { $s = 'abc'; $s['1e0'] = 'x'; return $s; },
    'nested isset' => function () {
        $s = 'abc';
        return [isset($s[1.5][0]), isset($s['1x'][0]), isset($s['x'][0]), empty($s['1x'][0]), $s['1x'][0] ?? 'd', isset($s[9][0]), isset($s[1][0][0])];
    },
    'nested isset, array key' => function () { $s = 'abc'; return isset($s[[]][0]); },
    'float isset' => function () { $s = 'abc'; return [isset($s[INF]), isset($s[NAN]), isset($s[1e30])]; },
];
foreach ($cases as $name => $case) {
    echo "$name: ";
    try { echo json_encode($case()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
--EXPECT--
nested index: Error Cannot use string offset as an array
nested append: Error Cannot use string offset as an array
nested property: Error Cannot use string offset as an object
three levels: Error Cannot use string offset as an array
converted key: [String offset cast occurred] Error Cannot use string offset as an array
in an array: Error Cannot use string offset as an array
in a property: Error Cannot use string offset as an array
list target: Error Cannot use string offset as an array
foreach target: Error Cannot use string offset as an array
nested reference: Error Cannot use string offset as an array
property reference: Error Cannot use string offset as an object
property reference, no key: TypeError Cannot access offset of type string on string
appended reference: Error [] operator not supported for strings
reference: [Illegal string offset "1x"] Error Cannot create references to/from string offsets
nested unset: Error Cannot use string offset as an array
property unset: Error Cannot use string offset as an object
unset: Error Cannot unset string offsets
nested ??=: Error Cannot use string offset as an array
assign-op: Error Cannot use assign-op operators with string offsets
increment: Error Cannot increment/decrement string offsets
assign-op, no key: TypeError Cannot access offset of type string on string
nested increment: Error Cannot use string offset as an array
property increment: Error Cannot use string offset as an object
append: Error [] operator not supported for strings
append-op: Error [] operator not supported for strings
negative: [Illegal string offset -9] "abc"
numeric keys: "zxy"
float key: TypeError Cannot access offset of type string on string
nested isset: [Illegal string offset "1x"] [Illegal string offset "1x"] [Illegal string offset "1x"] [true,true,false,false,"b",false,true]
nested isset, array key: TypeError Cannot access offset of type array on string
float isset: [The float INF is not representable as an int, cast occurred] [Implicit conversion from float INF to int loses precision] [The float NAN is not representable as an int, cast occurred] [Implicit conversion from float NAN to int loses precision] [The float 1.0E+30 is not representable as an int, cast occurred] [Implicit conversion from float 1.0E+30 to int loses precision] [true,true,false]
