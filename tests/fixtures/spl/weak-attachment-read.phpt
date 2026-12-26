--TEST--
WeakMap reads keep cloned maps separate and distinguish references to null
--FILE--
<?php
$one = new WeakMap;
$two = new WeakMap;
$key = new stdClass;
$one[$key] = null;
$two[$key] = ['n'=>3];
var_dump($one->offsetExists($key), isset($one[$key]), $one[$key]);
$copy = clone $two;
$two[$key]['n'] = 7;
$ref =& $copy[$key];
$ref = 9;
echo $two->offsetGet($key)['n'], " ", $copy[$key], "\n";
$ref = null;
var_dump(isset($copy[$key]), $copy->offsetExists($key), $copy->offsetGet($key));
unset($one[$key]);
try { $one->offsetGet($key); } catch (Error $e) { echo get_class($e), "\n"; }
try { $one->offsetExists(5); } catch (Throwable $e) { echo get_class($e), "\n"; }
unset($key);
echo count($one), " ", count($two), " ", count($copy), "\n";
--EXPECT--
bool(false)
bool(false)
NULL
7 9
bool(true)
bool(true)
NULL
Error
TypeError
0 0 0
