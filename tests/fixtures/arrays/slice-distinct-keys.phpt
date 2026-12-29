--TEST--
array_slice keeps distinct map keys, live aliases and fresh cursor and append state
--FILE--
<?php
$ref = 7;
$a = ['head'=>1, -8=>2, 'gone'=>3, 'a'=>&$ref, -3=>4, '02'=>['n'=>5], 13=>6, 'tail'=>7];
$a[91] = 'deleted';
unset($a['gone'], $a[91]);
end($a);
$keep = array_slice($a, -5, -1, true);
$reset = array_slice($a, 2, 4);
$keep['a'] = 77;
$reset['02']['n'] = 99;
$keep[] = $reset[] = 'new';
echo json_encode([$keep, $reset, $ref, $a['02'], key($a), key($keep), key($reset)]), "\n";
foreach ([false, true] as $keepKeys) {
    $b = array_slice($a, 1, 3, $keepKeys);
    $b[] = 'end';
    echo json_encode($b), "\n";
}
${'0'} = 'raw';
$b = compact('0');
$b[0] = 'integer';
for ($i = 0; $i < 25; ++$i) $b["field$i"] = $i;
unset($b['field1'], $b['field9']);
foreach ([false, true] as $keepKeys) {
    $c = array_slice($b, 0, -1, $keepKeys);
    $c[] = 'new';
    echo json_encode([array_slice(array_keys($c), 0, 3), $c[0], $c['field13'], isset($c['field24']), count($c), array_key_last($c)]), "\n";
}
$edge = ['x'=>1, PHP_INT_MIN=>2, PHP_INT_MAX=>3];
$d = array_slice($edge, 0, null, true);
try { $d[] = 4; } catch (Error $e) { echo $e->getMessage(), "\n"; }
echo json_encode([array_keys($d), array_slice($edge, 1, 0, true), array_slice($edge, PHP_INT_MAX)]), "\n";
--EXPECT--
[{"a":77,"-3":4,"02":{"n":5},"13":6,"14":"new"},{"a":77,"0":4,"02":{"n":99},"1":6,"2":"new"},77,{"n":5},"tail","a","a"]
{"0":2,"a":77,"1":4,"2":"end"}
{"-8":2,"a":77,"-3":4,"-2":"end"}
[["0",0,"field0"],"integer",13,false,25,1]
[["0",0,"field0"],"integer",13,false,25,1]
Cannot add element to the array as the next element is already occupied
[["x",-9223372036854775808,9223372036854775807],[],[]]
