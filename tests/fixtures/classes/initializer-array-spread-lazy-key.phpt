--TEST--
An earlier key conversion or append failure leaves a bad spread in an unused default lazy
--FILE--
<?php
function unused($x = [1.5 => 0, ...42]) {}
function negative($x = [-1.5 => 0, ...42]) {}
function outOfRange($x = [1e50 => 0, ...42]) {}
function nullKey($x = [null => 0, ...42]) {}
function nested($x = [[1.5 => 0], ...42]) {}
function overflow($x = [9223372036854775807 => 0, 1, ...42]) {}
function spreadOverflow($x = ['9223372036854775807' => 0, ...[1], ...42]) {}
echo "compiled\n";
unused([]);
--EXPECT--
compiled
