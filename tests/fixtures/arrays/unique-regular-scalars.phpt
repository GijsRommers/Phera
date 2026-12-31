--TEST--
SORT_REGULAR array_unique keeps first keys, cursor, append history and live aliases
--FILE--
<?php
function checkUnique($input) {
    $out = array_unique($input, SORT_REGULAR);
    echo json_encode($out), " cursor=", json_encode(key($out));
    $out[] = "tail";
    echo " append=", array_key_last($out), "\n";
}
$a = [3, 5, 3, 7, 5, 9];
unset($a[5]);
next($a);
next($a);
checkUnique($a);
var_dump(key($a),count($a));
checkUnique([PHP_INT_MAX, PHP_INT_MIN, PHP_INT_MAX, -1, 0, PHP_INT_MIN, 1, 256, 257, 256]);
checkUnique([-10 => 4, -7 => 3, -6 => 4]);
checkUnique(['one'=>'alpha','two'=>'beta',23=>'alpha',25=>'',32=>'',45=>'beta']);
checkUnique(["a\0b", "a", "a\0b", "a\0", "", "", "12abc", "12abc"]);
checkUnique(['a', 'b', '01', '1', '1e0', ' 1 ', 'a']);
checkUnique([1, 1, 2, '02', false, null, true]);
checkUnique([1, 2, 1, [1], [1], 2]);
$ref = 10;
$x = [&$ref, 10, 11, 10];
$y = array_unique($x, SORT_REGULAR);
$ref = 99;
var_dump($y[0], $y[2]);
echo bin2hex(implode('|', array_unique(["\xff", "x", "\xff", "\0", "\0"], SORT_REGULAR))), "\n";
--EXPECT--
{"0":3,"1":5,"3":7} cursor=3 append=6
int(2)
int(5)
{"0":9223372036854775807,"1":-9223372036854775808,"3":-1,"4":0,"6":1,"7":256,"8":257} cursor=0 append=10
{"-10":4,"-7":3} cursor=-10 append=-5
{"one":"alpha","two":"beta","25":""} cursor="one" append=46
{"0":"a\u0000b","1":"a","3":"a\u0000","4":"","6":"12abc"} cursor=0 append=8
["a","b","01"] cursor=0 append=7
{"0":1,"2":2,"4":false} cursor=0 append=7
{"0":1,"1":2,"3":[1]} cursor=0 append=6
int(99)
int(11)
ff7c787c00
