--TEST--
A guarded ArrayAccess read distinguishes numbers, numeric strings and missing keys
--FILE--
<?php
class Columns implements ArrayAccess {
    private array $store = ['key' => 'ok', 2 => 'number', '02' => 'padded'];
    public function offsetGet($key): mixed {
        if ($key === '2') return 'string';
        return $this->store[$key];
    }
    public function offsetExists($key): bool { return isset($this->store[$key]); }
    public function offsetSet($key, $value): void { $this->store[$key] = $value; }
    public function offsetUnset($key): void { unset($this->store[$key]); }
}
$row = new Columns;
foreach (['key', 2, '2', '02'] as $name) {
    echo $row[$name], "\n";
}
unset($row['key']);
set_error_handler(function ($severity, $message) { echo $message, "\n"; });
var_dump($row['key']);
restore_error_handler();
?>
--EXPECT--
ok
number
string
padded
Undefined array key "key"
NULL
