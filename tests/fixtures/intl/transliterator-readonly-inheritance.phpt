--TEST--
Public readonly properties have the same implicit setter in internal and user classes
--FILE--
<?php
class Inherited extends Transliterator {}
class Redeclared extends Transliterator { public readonly string $id; }
class Base { public readonly string $id; }
class Derived extends Base { public readonly string $id; }
foreach ([Inherited::class, Redeclared::class, Derived::class] as $class) {
    $property = new ReflectionProperty($class, 'id');
    echo $property->getDeclaringClass()->getName(), ' ', $property->getType(), "\n";
    var_dump($property->isReadOnly(), $property->isProtectedSet());
}
$t = Transliterator::create('Lower');
try {
    $t->id = 'Upper';
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
--EXPECT--
Transliterator string
bool(true)
bool(true)
Redeclared string
bool(true)
bool(true)
Derived string
bool(true)
bool(true)
Cannot modify readonly property Transliterator::$id
