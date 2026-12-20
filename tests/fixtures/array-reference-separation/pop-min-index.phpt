--TEST--
Popping PHP_INT_MIN restores automatic indexing on a mixed array with references
--FILE--
<?php
$a = ['key' => 'before', PHP_INT_MIN => 1];
$ref =& $a['key'];
array_pop($a);
$b = $a;
$a[] = 'zero';
$b[-4] = 'negative';
$b[] = 'next';
$ref = 'after';
echo json_encode($a), "\n", json_encode($b), "\n";
--EXPECT--
{"key":"after","0":"zero"}
{"key":"after","-4":"negative","-3":"next"}
