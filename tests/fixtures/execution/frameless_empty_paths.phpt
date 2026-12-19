--TEST--
Late static constants and empty property loops preserve errors, aliases and iterator callbacks
--FILE--
<?php
class BaseReader {
    protected const KEY = "base";
    public $items = [];
    function key() { return static::KEY; }
    function each() {
        foreach ($this->items as $name => $item) echo "$name=$item\n";
    }
    function walk(): void {
        foreach ($this->items as $item) echo "v=$item\n";
    }
    function required(): ?int {
        foreach ($this->items as $item) return 7;
    }
}
class OtherReader extends BaseReader { protected const KEY = "sub"; }
class Taken implements IteratorAggregate {
    public function getIterator(): Traversable { echo "iterator\n"; yield "obj" => 8; }
}
class Missing {
    public array $items;
    function each() { foreach ($this->items as $item) echo $item; }
    function key() { return static::MISSING; }
}
function readKey($r) {
    try { echo $r->key(), "\n"; }
    catch (Error $e) { echo $e->getMessage(), "\n"; }
}
function visit($r) {
    try { $r->each(); }
    catch (Error $e) { echo $e->getMessage(), "\n"; }
}
$a = new BaseReader; $b = new OtherReader; $m = new Missing;
foreach ([$a,$a,$b,$b,$a,$m,$m] as $r) readKey($r);
set_error_handler(function ($level, $msg) { echo $msg, "\n"; });
foreach ([[], [], ["a"=>5], [], new Taken, null, [], [9]] as $items) {
    $a->items=$items;
    visit($a);
    $a->walk();
}
restore_error_handler();
$hold = [];
$a->items =& $hold;
visit($a);
$hold[] = 11;
visit($a);
visit($m);
visit($m);
for ($i=0; $i<2; ++$i) {
    try { $b->required(); }
    catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
--EXPECT--
base
base
sub
sub
base
Undefined constant Missing::MISSING
Undefined constant Missing::MISSING
a=5
v=5
iterator
obj=8
iterator
v=8
foreach() argument must be of type array|object, null given
foreach() argument must be of type array|object, null given
0=9
v=9
0=11
Typed property Missing::$items must not be accessed before initialization
Typed property Missing::$items must not be accessed before initialization
BaseReader::required(): Return value must be of type ?int, none returned
BaseReader::required(): Return value must be of type ?int, none returned
