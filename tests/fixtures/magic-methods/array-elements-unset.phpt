--TEST--
__unset and offsetUnset over the object's own array
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class Item { function __construct(public $n) {} function __destruct() { echo "~$this->n(", debug_backtrace()[1]["function"] ?? "", ") "; } }
class Bag implements ArrayAccess {
    public $data = [];
    function __unset($n) { unset($this->data[$n]); }
    function __set($n, $v) { $this->data[$n] = $v; }
    function offsetUnset($n): void { unset($this->data[$n]); }
    function offsetSet($n, $v): void { if ($n === null) { $this->data[] = $v; } else { $this->data[$n] = $v; } }
    function offsetGet($n): mixed { return $this->data[$n]; }
    function offsetExists($n): bool { return isset($this->data[$n]); }
}
function plain() {
    $bag = new Bag;
    for ($i = 0; $i < 3; $i++) {
        $bag->a = $i; $bag["b"] = [$i]; $bag[] = "x"; $bag["9"] = 9;
        $copy = $bag->data; $reference = &$bag->data["b"];
        unset($bag->a, $bag->none, $bag["b"], $bag["9"], $bag["none"], $bag[1.5], $bag[null]);
        $reference = "still";
        echo json_encode([$bag->data, $copy, $reference]), "\n";
        unset($reference);
    }
    $copy = $bag->data; foreach ($bag->data as $k => $v) { unset($bag[$k]); echo $k, $v, count($bag->data), " "; }
    $bag[] = "next"; echo json_encode($bag->data), json_encode($copy), "\n";
}
function released() {
    $bag = new Bag;
    for ($i = 0; $i < 3; $i++) {
        $bag->a = new Item($i); $bag["b"] = [new Item("b$i")]; $bag["c"] = $i;
        unset($bag->a); echo "one "; unset($bag["b"]); echo "two "; unset($bag["c"]); echo count($bag->data), "\n";
    }
}
plain(); released(); plain();
$text = new Bag; $text->data = "text";
try { unset($text->a); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$none = new Bag; $none->data = null; unset($none->a, $none["a"]); var_dump($none->data);
--EXPECT--

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[["x"],{"a":0,"b":[0],"0":"x","9":9},"still"]

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[{"0":"x","10":"x"},{"0":"x","a":1,"b":[1],"10":"x","9":9},"still"]

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[{"0":"x","10":"x","11":"x"},{"0":"x","10":"x","a":2,"b":[2],"11":"x","9":9},"still"]
0x2 10x1 11x0 {"12":"next"}{"0":"x","10":"x","11":"x"}
~0(__unset) one ~b0(offsetUnset) two 0
~1(__unset) one ~b1(offsetUnset) two 0
~2(__unset) one ~b2(offsetUnset) two 0

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[["x"],{"a":0,"b":[0],"0":"x","9":9},"still"]

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[{"0":"x","10":"x"},{"0":"x","a":1,"b":[1],"10":"x","9":9},"still"]

Deprecated: Implicit conversion from float 1.5 to int loses precision in FILE on line 8
[{"0":"x","10":"x","11":"x"},{"0":"x","10":"x","a":2,"b":[2],"11":"x","9":9},"still"]
0x2 10x1 11x0 {"12":"next"}{"0":"x","10":"x","11":"x"}
Cannot unset string offsets
NULL
