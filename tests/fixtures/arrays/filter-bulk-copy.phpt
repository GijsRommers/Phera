--TEST--
array_filter starts fresh and preserves live aliases and warnings
--FILE--
<?php
$a = [1, "yes", [3]];
$b = array_filter($a);
$a[0] = 2;
$b[2][0] = 4;
echo json_encode([$a, $b]), "\n";
next($a);
$c = array_filter($a, null);
echo current($a), "|", current($c), "\n";
$d = [10, 20, 30];
unset($d[2]);
$e = array_filter($d);
$d[] = $e[] = 40;
echo json_encode([$d, $e]), "\n";
$empty = ['x'];
unset($empty[0]);
$e = array_filter($empty);
$e[] = 1;
echo json_encode($e), "\n";
$n = 4;
$refs = [0, &$n, "0", true, "y"=>null, 3];
$filtered = array_filter($refs);
$filtered[1] = 5;
echo $n, "|", json_encode($filtered), "\n";
set_error_handler(function ($errno, $msg) { echo $msg, "\n"; });
echo count(array_filter([1, 2, NAN, 0])), "\n";
--EXPECT--
[[2,"yes",[3]],[1,"yes",[4]]]
yes|2
[{"0":10,"1":20,"3":40},[10,20,40]]
[1]
5|{"1":5,"3":true,"4":3}
unexpected NAN value was coerced to bool
3
