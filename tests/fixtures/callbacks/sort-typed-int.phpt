--TEST--
Sorts whose callback converts its arguments
--FILE--
<?php
$a=[3,"2",1.0,true,"7",0]; $f=function(int $a,int $b):int{echo gettype($a),gettype($b)," ";return $a<=>$b;}; usort($a,$f); var_dump($a);
--EXPECT--
integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger integerinteger array(6) {
  [0]=>
  int(0)
  [1]=>
  float(1)
  [2]=>
  bool(true)
  [3]=>
  string(1) "2"
  [4]=>
  int(3)
  [5]=>
  string(1) "7"
}
