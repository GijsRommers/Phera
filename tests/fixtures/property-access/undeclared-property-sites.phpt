--TEST--
property-access: undeclared properties at different places, read and written by the same code
--FILE--
<?php
// One place in the code reads, writes and counts undeclared properties of
// objects in which they are at different positions, or missing, or special.
function row(array $values): stdClass { $o = new stdClass; foreach ($values as $k => $v) $o->$k = $v; return $o; }
class Gone { function __construct(public $n) {} function __destruct() { echo "gone $this->n\n"; } }
#[AllowDynamicProperties] class Open { public $declared = 'd'; private $hidden = 'h'; }
class Getter { function __get($n) { echo "get $n\n"; return 7; } }
class Setter { function __set($n, $v) { echo "set $n\n"; } }
class Closed { protected $id = 'protected'; }

function read($rows) { $out = []; foreach ($rows as $row) $out[] = $row->id; return $out; }
function readAt($rows) { $out = []; for ($i = 0; $i < count($rows); $i++) $out[] = $rows[$i]->id; return $out; }
function readQuiet($rows) { $out = []; for ($i = 0; $i < count($rows); $i++) $out[] = $rows[$i]->id ?? 'none'; return $out; }
function sum($rows) { $sum = 0; foreach ($rows as $row) $sum += $row->id; return $sum; }
function write($rows, $value) { foreach ($rows as $row) $row->id = $value; }
function count_up($rows) { $r = []; foreach ($rows as $row) { $r[] = $row->id++; $r[] = ++$row->id; $r[] = $row->id--; } return $r; }

$long = []; foreach (range(1, 12) as $i) $long["k$i"] = $i;
$rows = [row(['id' => 1, 'name' => 'a']), row(['name' => 'b', 'id' => 2]), row($long + ['id' => 3]), row(['id' => 4.5]), new Open];
$rows[4]->id = 5;
echo json_encode(read($rows)), json_encode(readAt($rows)), json_encode(readQuiet($rows)), sum($rows), "\n";

// Missing: a warning, null, and a write that adds the property at the end.
$rows[] = row(['x' => 1]);
var_dump(read($rows)[5], readAt($rows)[5], readQuiet($rows)[5], sum($rows));
write([$rows[5]], 'new');
var_dump($rows[5]);

// Unset and added again: it moves behind the others.
unset($rows[0]->id);
echo json_encode(readQuiet($rows)), "\n";
write($rows, 'w');
echo json_encode($rows), "\n";

// A copy keeps its own.
$copy = clone $rows[2];
write([$copy], 'copy');
echo $rows[2]->id, ' ', $copy->id, "\n";

// References are written through and stay references.
$value = 1; $rows[1]->id = &$value;
write($rows, 10); echo $value, "\n";
echo json_encode(count_up($rows)), $value, ' ', sum($rows), "\n";

// The largest integer, and what is no integer.
$max = [row(['id' => PHP_INT_MAX])]; var_dump(count_up($max));
$text = [row(['id' => 'az'])]; try { var_dump(count_up($text)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$none = [row([])]; var_dump(count_up($none));

// What the property held goes at the write.
$held = [row(['id' => new Gone(1)]), row(['a' => 0, 'id' => new Gone(2)])];
foreach ($held as $i => $row) { echo "write $i\n"; $row->id = $i; }
write([row(['id' => new Gone(3)])], new Gone(4));
echo "after\n";

// The same places in the code with classes that have magic methods, or a
// property of that name that is not visible.
foreach ([new Getter, new Setter] as $object) {
    write([row(['id' => 0]), $object, row(['id' => 0])], 1);
    echo json_encode(read([row(['id' => 0]), $object, row(['id' => 0])])), "\n";
}
foreach (['read', 'readAt', 'readQuiet', 'sum'] as $f) {
    try { echo json_encode($f([row(['id' => 1]), new Closed])), "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
try { write([row(['id' => 1]), new Closed], 1); } catch (Error $e) { echo $e->getMessage(), "\n"; }

// In a class: $this has undeclared ones beside its own.
#[AllowDynamicProperties] class Bag {
    private $own = 1;
    function fill($n) { for ($i = 0; $i < $n; $i++) { $this->total = $i; $this->own += $this->total; $this->total++; } return [$this->own, $this->total]; }
}
class SubBag extends Bag { public $more = 1; }
foreach ([new Bag, new SubBag, new Bag] as $bag) echo json_encode($bag->fill(5)), json_encode($bag), "\n";

// Arrays and strings in place, copied on write.
$list = [row(['id' => [1, 2]]), row(['id' => 'text'])];
$copies = read($list); $copies[0][] = 3; $copies[1] .= '!';
echo json_encode($list), json_encode($copies), "\n";
for ($i = 0; $i < 3; $i++) { $list[0]->id[] = $i; $list[1]->id .= $i; }
echo json_encode($list), json_encode((object) ['a' => 1, 5 => 2]), "\n";
--EXPECTF--
[1,2,3,4.5,5][1,2,3,4.5,5][1,2,3,4.5,5]15.5

Warning: Undefined property: stdClass::$id in %s on line 11

Warning: Undefined property: stdClass::$id in %s on line 12

Warning: Undefined property: stdClass::$id in %s on line 14
NULL
NULL
string(4) "none"
float(15.5)
object(stdClass)#6 (2) {
  ["x"]=>
  int(1)
  ["id"]=>
  string(3) "new"
}
["none",2,3,4.5,5,"new"]
[{"name":"a","id":"w"},{"name":"b","id":"w"},{"k1":1,"k2":2,"k3":3,"k4":4,"k5":5,"k6":6,"k7":7,"k8":8,"k9":9,"k10":10,"k11":11,"k12":12,"id":"w"},{"id":"w"},{"declared":"d","id":"w"},{"x":1,"id":"w"}]
w copy
10
[10,12,12,10,12,12,10,12,12,10,12,12,10,12,12,10,12,12]11 66
array(3) {
  [0]=>
  int(9223372036854775807)
  [1]=>
  float(9.223372036854776E+18)
  [2]=>
  float(9.223372036854776E+18)
}

Deprecated: Increment on non-numeric string is deprecated, use str_increment() instead in %s on line 16

Deprecated: Increment on non-numeric string is deprecated, use str_increment() instead in %s on line 16

Deprecated: Decrement on non-numeric string has no effect and is deprecated in %s on line 16
array(3) {
  [0]=>
  string(2) "az"
  [1]=>
  string(2) "bb"
  [2]=>
  string(2) "bb"
}

Warning: Undefined property: stdClass::$id in %s on line 16
array(3) {
  [0]=>
  NULL
  [1]=>
  int(2)
  [2]=>
  int(2)
}
write 0
gone 1
write 1
gone 2
gone 3
gone 4
after

Deprecated: Creation of dynamic property Getter::$id is deprecated in %s on line 15
[0,1,0]
set id

Warning: Undefined property: Setter::$id in %s on line 11
[0,null,0]
Cannot access protected property Closed::$id
Cannot access protected property Closed::$id
[1,"none"]
Cannot access protected property Closed::$id
Cannot access protected property Closed::$id
[11,5]{"total":5}
[11,5]{"more":1,"total":5}
[11,5]{"total":5}
[{"id":[1,2]},{"id":"text"}][[1,2,3],"text!"]
[{"id":[1,2,0,1,2]},{"id":"text012"}]{"a":1,"5":2}
