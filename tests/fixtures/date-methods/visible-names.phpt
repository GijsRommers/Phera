--TEST--
Method joins and counts use the calling scope and PHP declaration order
--FILE--
<?php
trait Named { function label() {} }
class Base {
    public function normal() {}
    protected function inherited() {}
    private function hidden() {}
    public static function names($type) {
        return [implode(';', get_class_methods($type)), count(get_class_methods($type))];
    }
}
class Child extends Base {
    use Named { label as protected alias; }
    private function localOnly() {}
    public static function own($type) {
        return [join('|', get_class_methods($type)), sizeof(get_class_methods($type))];
    }
}
class Other { public function one() {} }
function listing($type) {
    return [implode(':', get_class_methods($type)), count(get_class_methods($type))];
}
class_alias(Child::class, 'AliasChild');
foreach ([Child::class, new Child, 'AliasChild', Base::class, Other::class] as $class) {
    echo json_encode([listing($class), Base::names($class), Child::own($class)]), "\n";
}
spl_autoload_register(function($class) { echo "load $class\n"; });
try { listing('Missing'); } catch (TypeError $e) { echo "missing\n"; }
?>
--EXPECT--
[["own:label:normal:names",4],["own;alias;label;normal;inherited;hidden;names",7],["localOnly|own|alias|label|normal|inherited|names",7]]
[["own:label:normal:names",4],["own;alias;label;normal;inherited;hidden;names",7],["localOnly|own|alias|label|normal|inherited|names",7]]
[["own:label:normal:names",4],["own;alias;label;normal;inherited;hidden;names",7],["localOnly|own|alias|label|normal|inherited|names",7]]
[["normal:names",2],["normal;inherited;hidden;names",4],["normal|inherited|names",3]]
[["one",1],["one",1],["one",1]]
load Missing
missing
