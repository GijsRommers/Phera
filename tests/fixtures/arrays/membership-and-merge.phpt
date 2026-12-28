--TEST--
String membership follows aliases and merging renumbers only integer keys
--FILE--
<?php
function membership() {
    $alias = '01';
    $values = ['word', 'removed', &$alias, '1.0', '00', 42];
    unset($values[1]);
    foreach (['1', '00', '42', '1e0', 'word', 'other', 0, 1, 42] as $v) {
        echo (int) in_array($v, $values), (int) in_array($v, $values, true), "\n";
    }
    var_dump(in_array('  +4.2e1', $values), in_array('42x', $values));
    $alias = 'other';
    var_dump(in_array('other', $values), in_array('01', $values, true));
}
membership();
membership();

function mergeKeys($left, $right) {
    return array_merge($left, $right);
}
$left = ['id' => 1, 4 => 'first'];
$right = [9 => 'last', 'id' => 2];
echo json_encode(mergeKeys($left, $right)), "\n";
echo json_encode(mergeKeys($left, [])), "\n";
--EXPECT--
10
11
10
10
11
00
10
10
11
bool(true)
bool(false)
bool(true)
bool(false)
10
11
10
10
11
00
10
10
11
bool(true)
bool(false)
bool(true)
bool(false)
{"id":2,"0":"first","1":"last"}
{"id":1,"0":"first"}
