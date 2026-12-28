--TEST--
Dynamic method lookup keeps private scope and resumes at a failed send
--FILE--
<?php
class ParentRow {
    private function transform(int $value): int { return $value + 1; }
    public function read(string $method, string $key) {
        static $fields = ['x' => 6, 'text' => '20'];
        return $this->$method($fields[$key]);
    }
    public function change(&$field) { ++$field; }
}
class ChildRow extends ParentRow {
    public function transform(int $value): int { return $value + 100; }
    public function __call($method, $args) { return $method . '/' . $args[0]; }
}
$child = new ChildRow;
echo $child->read('TrAnSfOrM', 'x'), "\n";
echo $child->read('transform', 'text'), "\n";
$child->read('CHANGE', 'x');
echo $child->read('transform', 'x'), "\n";
echo $child->read('MiSs', 'x'), "\n";
set_error_handler(function ($severity, $message) { echo $message, "\n"; });
try {
    $child->read('TRANSFORM', 'missing');
} catch (TypeError $e) {
    echo "bad argument\n";
}
restore_error_handler();
--EXPECT--
7
21
8
MiSs/7
Undefined array key "missing"
bad argument
