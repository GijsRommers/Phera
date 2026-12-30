--TEST--
Unserialize preserves stdClass property names, aliases and class restrictions
--FILE--
<?php
$wire = 'O:8:"stdClass":4:{i:0;s:1:"a";s:2:"00";i:7;s:1:"0";i:8;s:4:"data";a:1:{s:1:"k";O:8:"stdClass":0:{}}}';
$object = unserialize($wire, ['allowed_classes' => ['STDCLASS']]);
echo serialize($object), "\n";
var_dump($object->{'0'}, $object->{'00'}, get_class($object->data['k']));
var_dump(get_class(unserialize($wire, ['allowed_classes' => false])));
$object->{"bin\0key"} = "a\0\xff";
$copy = unserialize(serialize($object));
echo bin2hex($copy->{"bin\0key"}), "\n";
$ref = 'a:2:{i:0;O:8:"stdClass":2:{s:1:"x";i:1;s:1:"y";R:3;}i:1;r:2;}';
$pair = unserialize($ref);
$pair[1]->x = 42;
var_dump($pair[0] === $pair[1], $pair[0]->y);
class TypedChild extends stdClass { public int $id; }
try {
    unserialize('O:10:"TypedChild":1:{s:2:"id";s:1:"x";}');
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
--EXPECT--
O:8:"stdClass":3:{s:1:"0";i:8;s:2:"00";i:7;s:4:"data";a:1:{s:1:"k";O:8:"stdClass":0:{}}}
int(8)
int(7)
string(8) "stdClass"
string(22) "__PHP_Incomplete_Class"
6100ff
bool(true)
int(42)
Cannot assign string to property TypedChild::$id of type int
