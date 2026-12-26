--TEST--
UTF-8 slice and search boundaries, reverse offsets and invalid sequences
--FILE--
<?php
$s = str_repeat('aé東京😀', 8);
echo mb_strlen($s), "\n";
echo mb_substr($s, 16, 5), "\n";
echo mb_substr($s, -17, -12), "\n";
echo mb_substr($s, -100, 4), "\n";
var_dump(mb_substr($s, 39, -5));
var_dump(mb_strpos($s, '東京', 13), mb_strrpos($s, '東京', -3));
var_dump(mb_strrpos($s, '', -3), mb_strpos($s, '😀', -1));
var_dump(mb_substr_count($s, '😀a'), mb_substr_count('ééé', 'éé'));
mb_substitute_character(0x2603);
$bad = "a\xe1\x80xé😀";
echo mb_substr($bad, -4, -1), "\n";
var_dump(mb_substr_count($bad, '☃'));
--EXPECT--
40
é東京😀a
京😀aé東
aé東京
string(0) ""
int(17)
int(37)
int(37)
int(39)
int(7)
int(1)
☃xé
int(0)
