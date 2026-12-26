--TEST--
A temporary that is compared goes before the variable is assigned
--FILE--
<?php
class Item {
    function __construct(public $name) {}
    function __destruct() { echo "- {$this->name}\n"; }
}
function item($name) { return new Item($name); }
function check() {
    $a = new Item('old a');
    $a = item('new a') === null;
    echo "a\n";
    $b = new Item('old b');
    $b = new Item('new b') != null;
    echo "b\n";
    $c = new Item('old c');
    $c = item('new c') <=> null;
    echo "c\n";
    $d = null === new Item('new d');
    echo "d\n";
    $e = [new Item('new e')] == [];
    echo "e\n";
    var_dump($a, $b, $c, $d, $e);
}
check();
// A short function assigns the result without a temporary.
function object_first() { $x = new Item('object') == null; echo "after\n"; return $x; }
function object_last() { $x = null === item('last'); echo "after\n"; return $x; }
function object_replaced() { $x = new Item('old'); $x = item('new') != 1; echo "after\n"; return $x; }
function list_and_number() { $x = [new Item('list')] == 1; echo "after\n"; return $x; }
function list_and_text() { $x = [new Item('list')] < 'text'; echo "after\n"; return $x; }
function two_lists() { $x = [new Item('first')] == [new Item('second')]; echo "after\n"; return $x; }
function from_a_call() { $f = fn() => [new Item('returned')]; $x = $f() <=> 1; echo "after\n"; return $x; }
foreach (['object_first', 'object_last', 'object_replaced', 'list_and_number', 'list_and_text', 'two_lists', 'from_a_call'] as $name) {
    echo "$name\n";
    var_dump($name());
}
--EXPECTF--
- new a
- old a
a
- new b
- old b
b
- new c
- old c
c
- new d
d
- new e
e
bool(false)
bool(true)
int(1)
bool(false)
bool(false)
object_first
- object
after
bool(false)
object_last
- last
after
bool(false)
object_replaced

Notice: Object of class Item could not be converted to int in %s on line 27
- new
- old
after
bool(false)
list_and_number
- list
after
bool(false)
list_and_text
- list
after
bool(false)
two_lists
- first
- second
after
bool(false)
from_a_call
- returned
after
int(1)
