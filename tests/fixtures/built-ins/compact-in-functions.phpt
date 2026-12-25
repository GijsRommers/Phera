--TEST--
compact() reads the variables of the calling function
--FILE--
<?php
class Box {
    public function own($a) { $b = 2; return compact('a', 'b', 'this'); }
}
function values($first, &$second) {
    static $kept = 'kept';
    global $shared;
    $third = [1];
    $name = 'later';
    $$name = 'dynamic';
    $all = compact('first', 'second', 'kept', 'shared', 'third', 'later');
    $all['second'] = 'changed';
    $all['third'][] = 2;
    return [$all, $second, $third];
}
function undefined() { $x = 1; $gone = 1; unset($gone); return compact('x', 'nothing', 'gone', ['x', ['nested']]); }
function twice() { $a = 1; $b = 2; return compact('b', 'a', 'b'); }
function number() { ${'5'} = 'five'; return compact('5'); }
function nullable() { $n = null; return compact('n'); }
$shared = 'global';
$second = 'by reference';
for ($i = 0; $i < 2; $i++) {
    var_dump(array_keys((new Box)->own(1)));
    echo json_encode(values(1, $second)), "\n";
    echo json_encode(undefined()), "\n";
    echo json_encode(twice()), json_encode(nullable()), "\n";
    foreach (number() as $key => $value) { var_dump($key, $value); }
    echo json_encode(compact('shared', 'second')), "\n";
}
$dynamic = 'compact';
try { $dynamic('shared'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { compact(1); } catch (Error $e) { echo $e->getMessage(), "\n"; }
--EXPECTF--
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(4) "this"
}
[{"first":1,"second":"changed","kept":"kept","shared":"global","third":[1,2],"later":"dynamic"},"by reference",[1]]

Warning: compact(): Undefined variable $nothing in %s on line 16

Warning: compact(): Undefined variable $gone in %s on line 16

Warning: compact(): Undefined variable $nested in %s on line 16
{"x":1}
{"b":2,"a":1}{"n":null}
string(1) "5"
string(4) "five"
{"shared":"global","second":"by reference"}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(4) "this"
}
[{"first":1,"second":"changed","kept":"kept","shared":"global","third":[1,2],"later":"dynamic"},"by reference",[1]]

Warning: compact(): Undefined variable $nothing in %s on line 16

Warning: compact(): Undefined variable $gone in %s on line 16

Warning: compact(): Undefined variable $nested in %s on line 16
{"x":1}
{"b":2,"a":1}{"n":null}
string(1) "5"
string(4) "five"
{"shared":"global","second":"by reference"}
Cannot call compact() dynamically

Warning: compact(): Argument #1 must be string or array of strings, int given in %s on line 32
