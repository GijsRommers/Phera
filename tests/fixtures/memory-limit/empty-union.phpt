--TEST--
Array union with an empty list separates references and copies the correct cursor
--FILE--
<?php
function add($a, $b) { return $a + $b; }
$a = [1, 2, 3];
$b = add($a, []);
$c = add([], $a);
$b[0] = 4;
$c[] = 5;
echo json_encode([$a, $b, $c]), "\n";
next($a);
echo key(add($a, [])), ' ', key(add([], $a)), "\n";
$ref =& $a[0];
$b = add($a, []);
$c = add([], $a);
$ref = 6;
echo $b[0], ' ', $c[0], "\n";
$a = [1, 2, 3];
unset($a[2]);
$b = add($a, []);
$c = add([], $a);
$b[] = $c[] = 7;
echo array_key_last($b), ' ', array_key_last($c), "\n";
?>
--EXPECT--
[[1,2,3],[4,2,3],[1,2,3,5]]
1 0
6 6
3 2
