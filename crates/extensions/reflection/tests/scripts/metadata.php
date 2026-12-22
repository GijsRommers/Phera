<?php
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Label {
    function __construct(public mixed $data, public bool $enabled = false) {}
}

class Counter {
    static int $calls = 0;
    function __construct() {
        echo "evaluation ", ++self::$calls, "\n";
    }
}

#[Label([], enabled: true), Label(new Counter)]
class Record {
    #[Label('version')]
    final public const int VERSION = 1;

    #[Label('name')]
    private ?string $name = null;

    #[Label('read')]
    public function read(#[Label('limit')] int|string $limit): ?string { return null; }
}

enum Color: string { case Blue = 'b'; }

$class = new ReflectionClass(Record::class);
$property = $class->getProperty('name');
$constant = $class->getReflectionConstant('VERSION');
$method = $class->getMethod('read');
$param = $method->getParameters()[0];
$enum = new ReflectionEnum(Color::class);
for ($i = 0; $i < 3; ++$i) {
    $props = $class->getProperties(ReflectionProperty::IS_PRIVATE);
    var_dump($props[0] !== $class->getProperties()[0], $props[0]->name, $props[0]->class,
        count($class->getProperties(0)), count($class->getProperties(null)));
    var_dump($property->getName(), $property->getModifiers(), $property->isPrivate(),
        $property->isPublic(), $property->isStatic(), $property->isReadOnly(),
        $property->hasType(), $property->hasDefaultValue(), $property->isPromoted());
    var_dump($constant->getName(), $constant->getModifiers(), $constant->isFinal(),
        $constant->isPublic(), $constant->hasType(), $constant->isEnumCase());
    foreach ([$property, $constant, $param] as $typed) {
        $type = $typed->getType();
        var_dump($type !== $typed->getType(), get_class($type), (string)$type);
    }
    var_dump($method->getReturnType() !== $method->getReturnType(),
        $enum->getBackingType() !== $enum->getBackingType());
    foreach ([$class, $property, $constant, $method, $param] as $reflector) {
        $attrs = $reflector->getAttributes('LABEL', 0);
        var_dump(count($attrs), $attrs[0] !== $reflector->getAttributes()[0]);
        foreach ($attrs as $a) {
            var_dump($a->getName(), $a->getTarget(), $a->isRepeated());
        }
    }
    [$literal, $expression] = $class->getAttributes();
    $copy = $literal->getArguments();
    $copy[0][] = 'changed';
    $copy['enabled'] = false;
    var_dump($literal->getArguments());
    var_dump($expression->getArguments()[0] !== $expression->getArguments()[0]);
}
spl_autoload_register(function ($name) { echo "autoload $name\n"; });
try {
    $class->getAttributes('MissingLabel', ReflectionAttribute::IS_INSTANCEOF);
} catch (Error $e) { echo $e->getMessage(), "\n"; }
try {
    $property->getAttributes(null, 4);
} catch (ValueError $e) { echo $e->getMessage(), "\n"; }
try {
    $property->isPrivate(true);
} catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
