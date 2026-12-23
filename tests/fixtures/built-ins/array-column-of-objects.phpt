--TEST--
array_column() reads the properties of objects as code does
--FILE--
<?php
class Model {
    private $data; public $public = 'public'; private $private = 'private'; protected $protected = 'protected'; public int $never;
    function __construct($data) { $this->data = $data; }
    function __isset($name) { echo "isset $name\n"; return isset($this->data[$name]); }
    function __get($name) { echo "get $name\n"; return $this->data[$name]; }
    static function inside(array $models, $column) { return array_column($models, $column); }
}
$models = [new Model(['id' => 1, 'name' => 'a']), new Model(['id' => 2])];
echo json_encode(array_column($models, 'id')), "\n";
echo json_encode(array_column($models, 'name', 'id')), "\n";
echo json_encode(array_column($models, null, 'id')), "\n";
echo json_encode(array_column($models, 'private')), json_encode(Model::inside($models, 'private')), "\n";
echo json_encode(array_column($models, 'protected')), json_encode(Model::inside($models, 'protected')), "\n";
echo json_encode(array_column($models, 'never')), json_encode(array_column($models, 'public')), "\n";
class Hooked { public $value = 2; public $double { get => $this->value * 2; } }
echo json_encode(array_column([new Hooked, ['double' => 'row'], new Hooked], 'double')), "\n";
class Throws { function __isset($name) { return true; } function __get($name) { throw new Exception($name); } }
try { array_column([new Model(['id' => 1]), new Throws], 'id'); } catch (Exception $error) { echo $error->getMessage(), preg_replace('/ .*\):/', '', $error->getTraceAsString()), "\n"; }
echo json_encode(array_column([(object) ['a' => 3, 1 => 'one'], new ArrayObject(['a' => 1])], 'a')), json_encode(array_column([(object) [1 => 'one']], 1)), "\n";
--EXPECT--
isset id
get id
isset id
get id
[1,2]
isset name
get name
isset id
get id
isset name
{"1":"a"}
isset id
get id
isset id
get id
{"1":{"public":"public"},"2":{"public":"public"}}
isset private
isset private
[]["private","private"]
isset protected
isset protected
[]["protected","protected"]
[]["public","public"]
[4,"row",4]
isset id
get id
id#0 [internal function]: Throws->__get('id')
#1 array_column(Array, 'id')
#2 {main}
[3]["one"]
