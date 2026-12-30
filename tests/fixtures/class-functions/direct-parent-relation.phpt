--TEST--
Class relation queries respect aliases, string policy and autoloading
--FILE--
<?php
interface Marker {}
class Base implements Marker {}
class Child extends Base {}
class Grandchild extends Child {}
class_alias(Base::class, 'AliasBase');
spl_autoload_register(function ($name) { echo "load $name\n"; });
foreach ([new Child, Child::class, new Grandchild] as $source) {
    foreach (['Base', 'base', '\\Base', 'AliasBase', 'Marker', 'Child', 'Unknown'] as $name) {
        echo (int)is_a($source, $name), (int)is_a($source, $name, true),
             (int)is_subclass_of($source, $name), (int)is_subclass_of($source, $name, false), '|';
    }
    echo "\n";
}
var_dump(is_subclass_of('Missing', 'Base'));
?>
--EXPECT--
1111|1111|1111|1111|1111|1100|0000|
0110|0110|0110|0110|0110|0100|0000|
1111|1111|1111|1111|1111|1111|0000|
load Missing
bool(false)
