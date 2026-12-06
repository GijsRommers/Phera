--TEST--
array_map with a null callback and one array preserves its reference elements and pointer
--FILE--
<?php
$value = 1;
$array = [&$value, 'next'];
next($array);
$mapped = array_map(null, $array);
$mapped[0] = 2;
$mapped[1] = 'changed';
var_dump($value, current($mapped), current($array));
?>
--EXPECT--
int(2)
string(7) "changed"
string(4) "next"
