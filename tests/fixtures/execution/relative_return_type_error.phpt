--TEST--
Return type errors use the declaring, parent and late-bound classes
--FILE--
<?php
class Root {}
class Item extends Root {
    function bad(): static {return new Item;}
    function badSelf(): self {return new Root;}
    function badParent(): parent {return new stdClass;}
    function badNull(): ?static {return new Item;}
    static function badUnion(): static|array {return new Item;}
    static function badStatic(): static {return new Item;}
    function badScalar(): static {return 1;}
}
class Sub extends Item {}
foreach (['bad', 'badSelf', 'badParent', 'badNull', 'badUnion','badStatic','badScalar'] as $name) {
    try { (new Sub)->$name(); } catch (TypeError $e) {echo $e->getMessage(), "\n";}
}
--EXPECT--
Item::bad(): Return value must be of type Sub, Item returned
Item::badSelf(): Return value must be of type Item, Root returned
Item::badParent(): Return value must be of type Root, stdClass returned
Item::badNull(): Return value must be of type ?Sub, Item returned
Item::badUnion(): Return value must be of type Sub|array, Item returned
Item::badStatic(): Return value must be of type Sub, Item returned
Item::badScalar(): Return value must be of type Sub, int returned
