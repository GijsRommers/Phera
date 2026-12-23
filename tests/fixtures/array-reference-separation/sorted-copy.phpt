--TEST--
Sorting a shared array separates it
--FILE--
<?php
// Sorting a shared array drops the references that only the array holds.
$kinds = fn($a, $b) => gettype($a) <=> gettype($b);
foreach (['sort', 'rsort', 'asort', 'ksort'] as $sort) {
    $value = 'b'; $list = [&$value, 'a', 1.5]; unset($value);
    $copy = $list; $sort($list);
    echo $sort, "\n"; var_dump($list, $copy);
}
foreach (['usort', 'uasort'] as $sort) {
    $value = null; $list = [&$value, 1]; unset($value);
    $copy = $list; $sort($list, $kinds);
    echo $sort, "\n"; var_dump($list, $copy);
}
$held = 2; $list = [&$held, 1]; $copy = $list; sort($list); $held = 3; echo json_encode([$list, $copy]), "\n";
--EXPECT--
sort
array(3) {
  [0]=>
  float(1.5)
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
rsort
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
asort
array(3) {
  [2]=>
  float(1.5)
  [1]=>
  string(1) "a"
  [0]=>
  string(1) "b"
}
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
ksort
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [2]=>
  float(1.5)
}
usort
array(2) {
  [0]=>
  NULL
  [1]=>
  int(1)
}
array(2) {
  [0]=>
  NULL
  [1]=>
  int(1)
}
uasort
array(2) {
  [0]=>
  NULL
  [1]=>
  int(1)
}
array(2) {
  [0]=>
  NULL
  [1]=>
  int(1)
}
[[1,3],[3,1]]
