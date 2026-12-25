--TEST--
get_object_vars() with dynamic, unset, private and numeric properties
--FILE--
<?php
$object = (object) ['b' => 1, 'a' => [2], '' => 'empty'];
$object->c = 3;
unset($object->b);
$object->b = 4;
var_dump(get_object_vars($object) === ['a' => [2], '' => 'empty', 'c' => 3, 'b' => 4]);
var_dump(get_object_vars((object) [5 => 'five', '-3' => 'minus', '05' => 'text']));
#[AllowDynamicProperties]
class Base {
    public $open = 1;
    protected $guarded = 2;
    private $hidden = 3;
    static $shared = 4;
    function inBase() { return get_object_vars($this); }
}
class Child extends Base {
    private $hidden = 'child';
    function inChild() { return get_object_vars($this); }
}
$child = new Child;
$child->extra = 5;
echo json_encode([get_object_vars($child), $child->inBase(), $child->inChild()]), "\n";
unset($child->open);
$child->open = 'again';
echo json_encode(get_object_vars($child)), "\n";
$vars = get_object_vars($object);
$vars['a'][] = 'copy';
$vars[] = 'next';
echo json_encode([$object, $vars]), "\n";
$object->self = &$object->a;
$vars = get_object_vars($object);
$vars['a'] = 'through the reference';
echo $object->self, "\n";
--EXPECT--
bool(true)
array(3) {
  [5]=>
  string(4) "five"
  [-3]=>
  string(5) "minus"
  ["05"]=>
  string(4) "text"
}
[{"open":1,"extra":5},{"open":1,"guarded":2,"hidden":3,"extra":5},{"open":1,"guarded":2,"hidden":"child","extra":5}]
{"open":"again","extra":5}
[{"a":[2],"":"empty","c":3,"b":4},{"a":[2,"copy"],"":"empty","c":3,"b":4,"0":"next"}]
through the reference
