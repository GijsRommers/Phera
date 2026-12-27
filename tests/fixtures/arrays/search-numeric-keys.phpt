--TEST--
Numeric string searches and filtered keys preserve loose and strict comparisons
--FILE--
<?php
$values = ['zero'=>0,'dropped'=>4,8=>10,'s'=>'10',-2=>-9,'tail'=>PHP_INT_MAX];
unset($values['dropped']);
foreach (['1e1', '  +10 ', '010', '10x', '-9', '0e9', '9223372036854775808', 10, true] as $n) {
    foreach ([true, false] as $strict) echo json_encode([in_array($n,$values,$strict),array_search($n,$values,$strict),array_keys($values,$n,$strict)]), "\n";
}
$v = 3;
$values = [null, 7, &$v, 'a', 3];
foreach (['3',3] as $n) {
    echo json_encode([array_search($n,$values),array_keys($values,$n)]), "\n";
    $v=5;
}
--EXPECT--
[false,false,[]]
[true,8,[8,"s"]]
[false,false,[]]
[true,8,[8,"s"]]
[false,false,[]]
[true,8,[8,"s"]]
[false,false,[]]
[false,false,[]]
[false,false,[]]
[true,-2,[-2]]
[false,false,[]]
[true,"zero",["zero"]]
[false,false,[]]
[true,"tail",["tail"]]
[true,8,[8]]
[true,8,[8,"s"]]
[false,false,[]]
[true,8,[8,"s",-2,"tail"]]
[2,[2,4]]
[4,[4]]
