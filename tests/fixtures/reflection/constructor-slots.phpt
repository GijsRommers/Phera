--TEST--
Reflector slots and positional, named and literal attribute constructor arguments
--FILE--
<?php
#[Attribute(Attribute::TARGET_CLASS | Attribute::IS_REPEATABLE)]
class Label {
    public function __construct(public string $name, public int $code) {}
}

#[Label(code: 3, name: 'first')]
#[Label('second', 4)]
class Record {
    public function __construct(public int $id, protected array $data) {}
}

class Defaults {
    public function __construct(public string $name = 'default') {}
}

class Numeric {
    public function __construct(public float $value) {}
}

#[Attribute(Attribute::TARGET_CLASS)]
class Limit {
    public function __construct(public int $value) {}
}

#[Limit(WithLimit::DEFAULT_LIMIT)]
class WithLimit {
    public const DEFAULT_LIMIT = 7;
}

function display(ReflectionClass $class): void {
    var_dump($class->name, get_object_vars($class));
    $properties = $class->getProperties();
    foreach ($properties as $property) {
        var_dump($property->name, $property->class, get_object_vars($property));
    }
    var_dump($properties[0] !== $class->getProperties()[0]);
    $payload = ['count' => 1];
    $record = $class->newInstanceArgs(['data' => $payload, 'id' => 19]);
    $properties[0]->setValue($record, 20);
    $payload['count'] = 2;
    var_dump($properties[0]->getValue($record), $properties[1]->getValue($record));
    var_dump($class->newInstance(31, [])->id);
    var_dump($class->newInstanceArgs([0 => 32, 'data' => []])->id);
    foreach ($class->getAttributes('lAbEl') as $attribute) {
        $label = $attribute->newInstance();
        var_dump($attribute->isRepeated(), $label->name, $label->code);
    }
    var_dump(count($class->getAttributes(Label::class, ReflectionAttribute::IS_INSTANCEOF)));
    foreach ([['id' => 1, 'unknown' => []], ['id' => 1, []]] as $args) {
        try {
            $class->newInstanceArgs($args);
        } catch (Throwable $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
    }
}

display(new ReflectionClass('rEcOrD'));
var_dump((new ReflectionClass(Defaults::class))->newInstanceArgs()->name);
var_dump((new ReflectionClass(Numeric::class))->newInstanceArgs([5])->value);
$attribute = (new ReflectionClass(WithLimit::class))->getAttributes()[0];
$first = $attribute->newInstance();
$first->value = 9;
var_dump($attribute->newInstance()->value, $attribute->newInstance()->value);
--EXPECT--
string(6) "Record"
array(1) {
  ["name"]=>
  string(6) "Record"
}
string(2) "id"
string(6) "Record"
array(2) {
  ["name"]=>
  string(2) "id"
  ["class"]=>
  string(6) "Record"
}
string(4) "data"
string(6) "Record"
array(2) {
  ["name"]=>
  string(4) "data"
  ["class"]=>
  string(6) "Record"
}
bool(true)
int(20)
array(1) {
  ["count"]=>
  int(1)
}
int(31)
int(32)
bool(true)
string(5) "first"
int(3)
bool(true)
string(6) "second"
int(4)
int(2)
Error: Unknown named parameter $unknown
Error: Cannot use positional argument after named argument
string(7) "default"
float(5)
int(7)
int(7)
