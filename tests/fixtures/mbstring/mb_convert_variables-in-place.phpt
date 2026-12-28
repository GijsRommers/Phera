--TEST--
mb_convert_variables() converts strings in place
--FILE--
<?php
// Strings are converted where they are; everything else stays what it was, also as a reference.
function show($name, ...$values) { echo str_pad("$name:", 18), str_replace(["\xE9", "\xE8"], ['<E9>', '<E8>'], json_encode($values, JSON_UNESCAPED_UNICODE | JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE)), "\n"; }

$string = "\xE9"; $list = ["\xE8", 1, null, 'k' => 2.5]; $copy = $list; $number = 5;
echo mb_convert_variables('UTF-8', 'ISO-8859-1', $string, $list, $number), "\n";
show('several', $string, $list, $copy, $number);

$name = "\xE9"; $count = 1; $list = [&$name, &$count];
mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
show('references', $list, bin2hex($name)); $name = 'new'; $count = 2; show('written', $list);

$list = ["\xE9", 5, 6]; foreach ($list as &$v) {} unset($v);
mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
$padded = array_pad($list, 4, 0); $list[1] = 'new'; show('ended', $list, $padded);

$list = ["\xE9", 5, 6]; foreach ($list as &$v) {} unset($v); $other = $list;
mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
$padded = array_pad($list, 4, 0); $list[1] = 'new'; show('ended, shared', $list, $padded, $other[1]);

$inner = ["\xE9", 3]; $list = [$inner, &$inner, 'x' => ['y' => ["\xE8", &$count]]]; $copy = $list;
mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
show('nested', $list); $inner[] = 4; $count = 3; show('written', $list, bin2hex($copy['x']['y'][0]));

$list = ["\xE9", 1, 2, 3]; unset($list[1], $list[3]); next($list);
mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
$list[] = 'next'; show('position', key($list), $list);

$list = ["\xE9", 5, "\xE8"];
foreach ($list as $key => &$v) {
    if ($key === 0) mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
    echo $key, ' ', bin2hex($v), "\n";
    $v = "written $key";
}
unset($v); show('during a loop', $list);

$deep = "\xE9"; for ($i = 0; $i < 5000; $i++) $deep = [$deep];
$before = $deep; mb_convert_variables('UTF-8', 'ISO-8859-1', $deep);
foreach ([$deep, $before] as $value) { while (is_array($value)) $value = $value[0]; echo bin2hex($value), "\n"; }
--EXPECT--
ISO-8859-1
several:          ["é",{"0":"è","1":1,"2":null,"k":2.5},{"0":"�","1":1,"2":null,"k":2.5},5]
references:       [["é",1],"e9"]
written:          [["é",2]]
ended:            [["é","new",6],["é","new",6,0]]
ended, shared:    [["é","new",6],["é",5,6,0],5]
nested:           [{"0":["é",3],"1":["é",3],"x":{"y":["è",2]}}]
written:          [{"0":["é",3],"1":["é",3,4],"x":{"y":["è",3]}},"e8"]
position:         [2,{"0":"é","2":2,"4":"next"}]
0 e9
1 35
2 c3a8
during a loop:    [["é","written 1","written 2"]]
c3a9
e9
