--TEST--
Packed property lists preserve inheritance, hooks, live objects and fresh reflector identity
--FILE--
<?php
#[Attribute]
class Route {
    public function __construct(public int $code, public string $path) {}
}
class ParentRecord {
    private int $secret = 4;
    protected int $count = 9;
}
#[AllowDynamicProperties, Route(path: '/home', code: 200)]
class Record extends ParentRecord {
    public function __construct(private int $id, public array $data) {}
    public int $double { get => $this->id * 2; }
}
function inspectRecord(ReflectionClass $class) {
    $data = ['label' => 'kept'];
    $record = $class->newInstanceArgs(['data' => $data, 'id' => 3]);
    $record->extra = 10;
    $data['label'] = 'changed';
    echo $record->data['label'], "\n";
    $props = $class->getProperties();
    foreach ($props as $p) {
        echo $p->getName(), '|';
    }
    echo "\n";
    var_dump($props[0] !== $class->getProperties()[0]);
    $props[0]->setValue($record, 6);
    echo $class->getProperty('double')->getValue($record), "\n";
    echo $class->getProperties(ReflectionProperty::IS_PROTECTED)[0]->getValue($record), "\n";
    $object = new ReflectionObject($record);
    echo $object->getProperty('extra')->getValue($record), "\n";
    $route = $class->getAttributes('rOuTe')[0]->newInstance();
    echo $route->path, ' ', $route->code, "\n";
    try {
        $class->newInstanceArgs(['data' => [], 'wrong' => 1]);
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
$class = new ReflectionClass(Record::class);
inspectRecord($class);
inspectRecord($class);
--EXPECT--
kept
id|data|double|count|
bool(true)
12
9
10
/home 200
Unknown named parameter $wrong
kept
id|data|double|count|
bool(true)
12
9
10
/home 200
Unknown named parameter $wrong
