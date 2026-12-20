--TEST--
Consumed method arguments and results preserve dynamic keys, binary strings and copy-on-write
--FILE--
<?php
class Bucket {
    public $rows;
    function __construct($key) {
        $this->rows = [$key => [PHP_INT_MAX, "ab\0cd"]];
    }
    function read($key) {
        return $this->rows[$key] ?? null;
    }
    function pass($value) {
        return $value;
    }
}
function relay($v) { return $v; }
function lookup($obj, &$field, &$key) {
    $out = relay($obj->pass($obj->{$field}[$key]));
    $out[1][0] = 'X';
    echo $out[0], ' ', bin2hex($out[1]), ' ', bin2hex($obj->read($key)[1]), "\n";
}
$key = implode("", ["a", "\0", "b"]);
$field = implode("", ["ro", "ws"]);
$bucket = new Bucket($key);
lookup($bucket, $field, $key);
$alias =& $key;
$alias = "missing";
var_dump($bucket->read($key));
$alias = "a\0b";
lookup($bucket, $field, $key);
foreach ([null, false, 1 << 47, PHP_INT_MIN, PHP_INT_MAX, -0.0, $bucket] as $v) {
    $result = (new Bucket($key))->pass(relay($v));
    var_dump(is_float($v) ? fdiv(1, $result) : $result === $v);
}
--EXPECT--
9223372036854775807 5862006364 6162006364
NULL
9223372036854775807 5862006364 6162006364
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
float(-INF)
bool(true)
