--TEST--
Arrays unpacked into max(), sprintf() and other built-in functions
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
$q=[3,1];
$r=&$q[0];
echo max(...$q),"\n";
$a=[1];
array_push($a,...$q);
var_dump($a);
$r=7;
var_dump($a);
$s=[[3,1,2]];
sort(...$s);
print_r($s);
array_unshift($a,...["x","y"]);
print_r($a);
array_multisort(...[[3,1]]);
--EXPECT--
3
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(3)
  [2]=>
  int(1)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(3)
  [2]=>
  int(1)
}
Array
(
    [0] => Array
        (
            [0] => 1
            [1] => 2
            [2] => 3
        )

)
Array
(
    [0] => x
    [1] => y
    [2] => 1
    [3] => 3
    [4] => 1
)
