--TEST--
Reflected construction preserves named binding, fresh identity, overrides and copy-on-write
--FILE--
<?php
#[Attribute]
class Label {
    public function __construct(public string $value) {}
}
#[Label(value: 'alpha')]
class Row {
    public function __construct(private int $id) {}
}
class ChildRow extends Row {}
class Box {
    public function __construct(public array $items) {}
}
class OverrideReflection extends ReflectionClass {
    public function newInstanceArgs(array $args = []): object {
        echo "override\n";
        return parent::newInstanceArgs($args);
    }
}
function hydrate(ReflectionClass $class, $value) {
    return $class->newInstanceArgs(['id' => $value]);
}
function exercise(int $i) {
    $class = new ReflectionClass(Row::class);
    $second = new ReflectionClass('rOw');
    var_dump($class !== $second, $class->name, $second->getName());
    $row = hydrate($class, $i);
    $property = $class->getProperties()[0];
    echo $property->class, ' ', $property->getValue($row), "\n";
    $property->setValue($row, $i + 2);
    echo $property->getValue($row), "\n";
    $attribute = $class->getAttributes(Label::class)[0];
    echo $attribute->newInstance()->value, "\n";
    $empty = $class->getProperties(ReflectionProperty::IS_PUBLIC);
    $empty[] = $property;
    var_dump($class->getProperties(ReflectionProperty::IS_PUBLIC));
    $items = [$i];
    $box = (new ReflectionClass(Box::class))->newInstanceArgs([$items]);
    $items[0] = -1;
    echo $box->items[0], "\n";
    try {
        $class->newInstanceArgs(['ID' => $i]);
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        hydrate($class, []);
    } catch (TypeError $e) {
        echo $e::class, "\n";
    }
}
exercise(3);
exercise(4);
hydrate(new OverrideReflection(ChildRow::class), 5);
--EXPECT--
bool(true)
string(3) "Row"
string(3) "Row"
Row 3
5
alpha
array(0) {
}
3
Unknown named parameter $ID
TypeError
bool(true)
string(3) "Row"
string(3) "Row"
Row 4
6
alpha
array(0) {
}
4
Unknown named parameter $ID
TypeError
override
