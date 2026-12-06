--TEST--
Empty attribute queries preserve filters, autoload and synthetic markers
--FILE--
<?php
#[Attribute]
class DirectAttribute {}
class DirectPlain
{
    public const C = 1;
    public int $property;
    public function plain() {}
}
#[DirectAttribute]
class DirectMarked {}
enum DirectEnum: string { case One = 'one'; }

$plain = new ReflectionClass(new DirectPlain());
$changed = $plain->getAttributes();
$changed[] = 1;
echo count($plain->getAttributes()), ' ';
echo count($plain->getAttributes(DirectAttribute::class)), ' ';
echo count($plain->getAttributes(null, ReflectionAttribute::IS_INSTANCEOF)), "\n";

foreach ([
    $plain->getMethod('plain'),
    $plain->getProperty('property'),
    $plain->getReflectionConstant('C'),
    new ReflectionClass(DirectEnum::class),
] as $reflector) {
    echo count($reflector->getAttributes('Unknown', 0)), "\n";
}

spl_autoload_register(function (string $class) {
    echo "autoload: $class\n";
    if ($class === 'DirectFilter') {
        class DirectFilter {}
    }
});
echo count($plain->getAttributes('DirectFilter', ReflectionAttribute::IS_INSTANCEOF)), "\n";
try {
    $plain->getAttributes('Unknown', ReflectionAttribute::IS_INSTANCEOF);
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}
try {
    $plain->getAttributes(null, 1);
} catch (ValueError $error) {
    echo $error->getMessage(), "\n";
}

echo (new ReflectionClass(DirectMarked::class))->getAttributes(DirectAttribute::class)[0]->getName(), "\n";
echo (new ReflectionClass(stdClass::class))->getAttributes()[0]->getName(), "\n";
echo (new ReflectionClass(AllowDynamicProperties::class))->getAttributes()[0]->getName(), "\n";
?>
--EXPECT--
0 0 0
0
0
0
0
autoload: DirectFilter
0
autoload: Unknown
Class "Unknown" not found
ReflectionClass::getAttributes(): Argument #2 ($flags) must be a valid attribute filter flag
DirectAttribute
AllowDynamicProperties
Attribute
