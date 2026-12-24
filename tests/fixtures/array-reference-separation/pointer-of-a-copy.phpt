--TEST--
The internal pointer of a copied array
--FILE--
<?php
// The internal pointer of a copy starts over when it was past the end.
function at(array $list) { return json_encode([current($list), key($list)]); }
$list = [1, 2]; end($list); next($list); $copy = $list; $copy[] = 3; echo at($copy), at($list), "\n";
$list[] = 3; echo at($list), "\n";
$list = ['x' => 1, 'y' => 2]; end($list); next($list); $copy = $list; $copy['z'] = 3; echo at($copy), at($list), "\n";
$list = [1, 2, 3]; end($list); unset($list[2]); $copy = $list; $copy[] = 3; echo at($copy), at($list), "\n";
$list = ['x' => 1, 'y' => 2, 'z' => 3]; unset($list['y']); next($list); $copy = $list; $copy['q'] = 3; echo at($copy), next($copy), "\n";
function grow(array $list) { $list[] = 5; return at($list); }
$list = [1, 2]; while (next($list)); echo grow($list), at($list), "\n";
--EXPECT--
[1,0][false,null]
[3,2]
[1,"x"][false,null]
[1,0][false,null]
[3,"z"]3
[1,0][false,null]
