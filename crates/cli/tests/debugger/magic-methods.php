<?php
class Bag implements ArrayAccess {
    private $data = [];
    function __get($name) { return $this->data[$name]; }
    function __set($name, $value) { $this->data[$name] = $value; }
    function __isset($name) { return isset($this->data[$name]); }
    function __unset($name) { unset($this->data[$name]); }
    function offsetGet($key): mixed { return $this->data[$key]; }
    function offsetSet($key, $value): void { $this->data[$key] = $value; }
    function offsetExists($key): bool { return isset($this->data[$key]); }
    function offsetUnset($key): void { unset($this->data[$key]); }
}
$bag = new Bag;
for ($round = 0; $round < 2; $round++) {
    $bag->one = 1;
    echo $bag->one, json_encode(isset($bag->one));
    unset($bag->one);
    echo json_encode((array) $bag == ["\0Bag\0data" => []]);
    $bag["two"] = 2;
    echo $bag["two"], json_encode(isset($bag["two"]));
    unset($bag["two"]);
    echo json_encode((array) $bag == ["\0Bag\0data" => []]), "\n";
}
