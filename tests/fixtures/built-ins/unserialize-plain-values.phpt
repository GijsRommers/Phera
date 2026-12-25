--TEST--
unserialize() of lists, maps, objects, references and broken data
--FILE--
<?php
class Point { public $x = 1; protected $y = 2; private $z = [3]; }
class Waking { public $n = 0; function __wakeup() { echo "wakeup\n"; $this->n++; } }
class Both { public $v; function __serialize(): array { return ['v' => 7]; } function __unserialize(array $data): void { $this->v = $data['v'] * 2; } }
$shared = new Point;
foreach ([[1, 'two', 3.5, null, true], ['a' => ['b' => ['c' => -1]], 5 => ''], [$shared, $shared], new Waking, [new Both], -0.0, "a:1:{s:1:\"x\";", PHP_INT_MIN] as $value) {
    $text = serialize($value);
    $back = unserialize($text);
    var_dump(serialize($back) === $text);
}
$pair = unserialize(serialize([$shared, $shared]));
var_dump($pair[0] === $pair[1]);
$cell = 1;
$linked = unserialize(serialize([&$cell, &$cell]));
$linked[0] = 'both';
echo $linked[1], "\n";
var_dump(unserialize('a:2:{s:1:"k";i:1;s:1:"k";i:2;}'), unserialize('a:1:{s:1:"5";i:1;}'));
foreach (['', 'x', 'i:5', 'a:1:{i:0;}', 's:5:"abc";', 'a:-1:{}', 'a:999999999:{i:0;i:1;}', 'O:5:"Point":1:{s:1:"x";R:9;}', 'i:5;rest', 'b:2;'] as $broken) {
    var_dump(unserialize($broken));
}
var_dump(unserialize('O:5:"Point":0:{}', ['allowed_classes' => false]));
--EXPECTF--
bool(true)
bool(true)
bool(true)
wakeup
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
both
array(1) {
  ["k"]=>
  int(2)
}
array(1) {
  [5]=>
  int(1)
}
bool(false)

Warning: unserialize(): Error at offset 0 of 1 bytes in %s on line 19
bool(false)

Warning: unserialize(): Error at offset 0 of 3 bytes in %s on line 19
bool(false)

Warning: unserialize(): Unexpected end of serialized data in %s on line 19

Warning: unserialize(): Error at offset 9 of 10 bytes in %s on line 19
bool(false)

Warning: unserialize(): Error at offset 10 of 10 bytes in %s on line 19
bool(false)

Warning: unserialize(): Error at offset 0 of 7 bytes in %s on line 19
bool(false)

Warning: unserialize(): Error at offset 13 of 22 bytes in %s on line 19
bool(false)

Warning: unserialize(): Error at offset 27 of 28 bytes in %s on line 19
bool(false)

Warning: unserialize(): Extra data starting at offset 4 of 8 bytes in %s on line 19
int(5)

Warning: unserialize(): Error at offset 0 of 4 bytes in %s on line 19
bool(false)
object(__PHP_Incomplete_Class)#2 (1) {
  ["__PHP_Incomplete_Class_Name"]=>
  string(5) "Point"
}
