--TEST--
Array literals preserve numeric key coercion, spread order, references and copy-on-write
--FILE--
<?php
function makeArray(int &$value, string $key, array $spread): array
{
    return [0 => $value, '2' => $value, $key => &$value, ...$spread, '02' => $value, $value];
}
$value = 10;
$array = makeArray($value, 'ref', ['tag' => false, 8 => 30]);
$copy = $array;
$copy['02'] = 40;
$value = 20;
echo json_encode($array), "\n", json_encode($copy), "\n";
echo json_encode(['0' => $value, 1 => $value]), "\n";
echo json_encode([3 => $value, 3 => 50, 4 => $value]), "\n";
echo json_encode(['-5' => $value, $value, 'name' => $value, $value]), "\n";
echo json_encode([2147483648 => $value, $value]), "\n";
--EXPECT--
{"0":10,"2":10,"ref":20,"tag":false,"3":30,"02":10,"4":10}
{"0":10,"2":10,"ref":20,"tag":false,"3":30,"02":40,"4":10}
[20,20]
{"3":50,"4":20}
{"-5":20,"-4":20,"name":20,"-3":20}
{"2147483648":20,"2147483649":20}
