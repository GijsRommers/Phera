--TEST--
Each class_uses result owns its cursor and separates on writes
--FILE--
<?php
trait Alpha {}
trait Beta {}
class ParentType { use Alpha; }
class ChildType extends ParentType { use Beta, Alpha; }
class NoTraits {}
foreach ([new ChildType, NoTraits::class] as $class) {
    $old = class_uses($class);
    $copy = class_uses($class);
    next($copy);
    unset($copy['Alpha']);
    $copy[] = 'new';
    echo json_encode([$old, $copy, class_uses($class), key($old)]), "\n";
}
--EXPECT--
[{"Beta":"Beta","Alpha":"Alpha"},{"Beta":"Beta","0":"new"},{"Beta":"Beta","Alpha":"Alpha"},"Beta"]
[[],["new"],[],null]
