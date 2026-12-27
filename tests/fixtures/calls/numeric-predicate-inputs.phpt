--TEST--
Direct predicates compare numeric strings to live integer cells without changing strict search
--FILE--
<?php
function check($needle, $haystack) {
    echo (int) is_numeric($needle), (int) in_array($needle, $haystack),
         (int) in_array($needle, $haystack, true), "\n";
}
$integer = -2;
$list = [0, 3, &$integer, 10, 'word'];
foreach (['3', '003', '+3', " 3.0\n", '-2', '1e1', '03x', 'word', '', '0', '-0', 3] as $n) {
    check($n, $list);
}
$integer = 8;
check('-2', $list);
check('8', $list);
check('9223372036854775808', [PHP_INT_MAX]);
check("3\0", [3]);
?>
--EXPECT--
110
110
110
110
110
110
000
011
000
110
110
111
100
110
110
000
