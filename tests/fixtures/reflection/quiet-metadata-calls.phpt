--TEST--
Reflection calls answered without a frame: class relationships, declaring reflectors, defaults, objects without a constructor and properties of objects of a subclass
--FILE--
<?php
interface Shape { const SIDES = 1; }
interface Named {}
interface Solid extends Shape {}
abstract class Base implements Shape {
    private int $id = 1;
    protected ?string $label = null;
    public $loose = 'base';
    public readonly int $once;
    public function describe(int $a, array $options = ['a' => [1, 2]], float $f = 1, $c = PHP_INT_SIZE) {}
    public function id() { return $this->id; }
}
/** Child doc */
class Child extends Base implements Named { public int $own = 5; private int $id = 7; }
class GrandChild extends Child {}
class Hooked extends Base { public $loose { get => 'hooked'; set { echo "set hook\n"; $this->loose = $value; } } }
class Magic extends Base {
    public function __get($n) { echo "__get $n\n"; return 'magic'; }
    public function __isset($n) { echo "__isset $n\n"; return true; }
    public function __set($n, $v) { echo "__set $n\n"; }
}
class Other { private int $id = 9; public $loose = 'other'; }
final class Counted { public static int $gone = 0; public function __construct() { echo "never\n"; } public function __destruct() { echo "destroyed\n"; } }
class Made { public array $list = [1]; public int $unset; public function __construct() { echo "never\n"; } }
enum Suit { case Hearts; const X = self::Hearts; }
trait Helper { private $helped = 'yes'; public function help($x = [1]) {} }
class Helping { use Helper; }

function show(callable $f): void {
    try { $value = $f(); } catch (Throwable $e) { $value = get_class($e) . ': ' . $e->getMessage(); }
    echo json_encode($value), "\n";
}
function twice(string $name, callable $f): void { for ($i = 0; $i < 3; $i++) { echo $name, ' '; show($f); } }

spl_autoload_register(function ($name) { echo "autoload $name\n"; if ($name === 'Late') { eval('class Late extends Child {}'); } });

$child = new ReflectionClass('Child');
foreach (['Base', 'base', '\\Base', 'Shape', 'Named', 'Child', 'GrandChild', 'Other', 'Solid', 'Suit'] as $name) {
    twice("sub $name", fn() => $child->isSubclassOf($name));
    twice("impl $name", fn() => $child->implementsInterface($name));
}
twice('sub object', fn() => $child->isSubclassOf(new ReflectionClass('Base')));
twice('sub object self', fn() => $child->isSubclassOf(new ReflectionObject(new Child)));
twice('sub enum', fn() => (new ReflectionEnum('Suit'))->isSubclassOf('UnitEnum'));
twice('sub interface', fn() => (new ReflectionClass('Solid'))->implementsInterface('Shape'));
twice('sub interface self', fn() => (new ReflectionClass('Solid'))->implementsInterface('Solid'));
twice('grand', fn() => (new ReflectionClass('GrandChild'))->isSubclassOf('Base'));
twice('missing', fn() => $child->isSubclassOf('Missing'));
twice('missing interface', fn() => $child->implementsInterface('Missing'));
twice('late', fn() => $child->isSubclassOf('Late'));
twice('late below', fn() => (new ReflectionClass('Late'))->isSubclassOf('Base'));
twice('wrong', fn() => $child->isSubclassOf(new stdClass));
twice('count', fn() => $child->isSubclassOf());

$base = new ReflectionClass('Base');
foreach ([new Child, new GrandChild, new Other, new stdClass, Suit::Hearts] as $object) {
    twice('instance ' . $object::class, fn() => $base->isInstance($object));
}
twice('instance wrong', fn() => $base->isInstance('Child'));

foreach (['id', 'label', 'loose', 'once'] as $name) {
    $property = new ReflectionProperty('Base', $name);
    foreach (['Child', 'GrandChild', 'Hooked', 'Magic', 'Other'] as $class) {
        $object = new $class;
        for ($i = 0; $i < 2; $i++) {
            echo "$class::$name\n";
            show(fn() => $property->isInitialized($object));
            show(fn() => $property->getValue($object));
            show(fn() => $property->getRawValue($object));
            show(fn() => $property->isLazy($object));
            if ($class === 'Other') continue;
            show(fn() => $property->setValue($object, 40 + $i));
            show(fn() => $property->setValue($object, 'text'));
            show(fn() => $property->setRawValue($object, 50 + $i));
            show(fn() => $property->getValue($object));
        }
    }
}
$object = new Child;
(new ReflectionProperty('Base', 'id'))->setValue($object, 3);
echo $object->id(), ' ', (new ReflectionProperty('Child', 'id'))->getValue($object), "\n";
$property = new ReflectionProperty('Base', 'loose');
$object = new Child; $alias = &$object->loose; $property->setValue($object, 'through'); echo $alias, ' ', $property->getValue($object), "\n";
$object = new Child; unset($object->loose);
show(fn() => $property->isInitialized($object)); show(fn() => $property->setValue($object, 'again')); show(fn() => $object->loose);
// Reflected through one class, read from another below the same parent.
$property = new ReflectionProperty('Child', 'loose');
foreach (['GrandChild', 'Hooked', 'Magic'] as $class) twice("across $class", fn() => $property->getValue(new $class));

foreach (['Made', 'Counted', 'Base', 'Shape', 'Suit', 'Helper', 'ArrayObject', 'Generator', 'Exception'] as $name) {
    $class = new ReflectionClass($name);
    for ($i = 0; $i < 3; $i++) {
        try { $made = $class->newInstanceWithoutConstructor(); echo get_class($made), "\n"; if ($name === 'Made') { var_dump($made); $made->list[] = 2; } unset($made); }
        catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}

$describe = new ReflectionMethod('Child', 'describe');
twice('declaring', fn() => $describe->getDeclaringClass()->name);
twice('declaring trait', fn() => (new ReflectionMethod('Helping', 'help'))->getDeclaringClass()->name);
twice('declaring enum', fn() => get_class((new ReflectionMethod('Suit', 'cases'))->getDeclaringClass()));
twice('declaring closure', fn() => (new ReflectionMethod(function () {}, '__invoke'))->getDeclaringClass()->name);
twice('counts', fn() => [$describe->getNumberOfParameters(), $describe->getNumberOfRequiredParameters(), $describe->isVariadic()]);
foreach ($describe->getParameters() as $parameter) {
    twice("default $parameter->name", fn() => $parameter->getDefaultValue());
    twice('function', fn() => [get_class($parameter->getDeclaringFunction()), $parameter->getDeclaringFunction()->name, $parameter->getDeclaringFunction()->class]);
}
$default = $describe->getParameters()[1]->getDefaultValue(); $default['a'][] = 3;
echo json_encode([$default, $describe->getParameters()[1]->getDefaultValue()]), "\n";
$parameter = (function () { $kept = 'kept'; return (new ReflectionFunction(function ($x) use ($kept) { return $kept; }))->getParameters()[0]; })();
twice('closure function', fn() => $parameter->getDeclaringFunction()->invoke(1));
twice('names', fn() => [$child->getInterfaceNames(), $base->getTraitNames(), (new ReflectionClass('Helping'))->getTraitNames(), (new ReflectionClass('Solid'))->getInterfaceNames()]);
twice('source', fn() => [basename($child->getFileName()) === basename(__FILE__), $child->getStartLine(), $child->getEndLine(), $child->getDocComment(), $base->getDocComment(), $child->getExtensionName()]);
twice('internal', fn() => [(new ReflectionClass('ArrayObject'))->getFileName(), (new ReflectionClass('ArrayObject'))->getExtensionName(), (new ReflectionFunction('strlen'))->getFileName(), (new ReflectionFunction('strlen'))->getStartLine()]);
$constant = new ReflectionClassConstant('Child', 'SIDES');
twice('constant', fn() => [$constant->getName(), $constant->isPublic(), $constant->isFinal(), $constant->getModifiers(), $constant->getDeclaringClass()->name, $constant->isEnumCase(), $constant->getDocComment()]);
$property = new ReflectionProperty('Child', 'label');
twice('flags', fn() => [$property->isProtected(), $property->isPrivate(), $property->isStatic(), $property->isFinal(), $property->isAbstract(), $property->isVirtual(), $property->isDefault(), $property->isDynamic(), $property->isPromoted(), $property->hasDefaultValue(), $property->isPrivateSet(), $property->isProtectedSet()]);
twice('extra', fn() => $property->isProtected(1));
--EXPECT--
sub Base true
sub Base true
sub Base true
impl Base "ReflectionException: Base is not an interface"
impl Base "ReflectionException: Base is not an interface"
impl Base "ReflectionException: Base is not an interface"
sub base true
sub base true
sub base true
impl base "ReflectionException: Base is not an interface"
impl base "ReflectionException: Base is not an interface"
impl base "ReflectionException: Base is not an interface"
sub \Base true
sub \Base true
sub \Base true
impl \Base "ReflectionException: Base is not an interface"
impl \Base "ReflectionException: Base is not an interface"
impl \Base "ReflectionException: Base is not an interface"
sub Shape true
sub Shape true
sub Shape true
impl Shape true
impl Shape true
impl Shape true
sub Named true
sub Named true
sub Named true
impl Named true
impl Named true
impl Named true
sub Child false
sub Child false
sub Child false
impl Child "ReflectionException: Child is not an interface"
impl Child "ReflectionException: Child is not an interface"
impl Child "ReflectionException: Child is not an interface"
sub GrandChild false
sub GrandChild false
sub GrandChild false
impl GrandChild "ReflectionException: GrandChild is not an interface"
impl GrandChild "ReflectionException: GrandChild is not an interface"
impl GrandChild "ReflectionException: GrandChild is not an interface"
sub Other false
sub Other false
sub Other false
impl Other "ReflectionException: Other is not an interface"
impl Other "ReflectionException: Other is not an interface"
impl Other "ReflectionException: Other is not an interface"
sub Solid false
sub Solid false
sub Solid false
impl Solid false
impl Solid false
impl Solid false
sub Suit false
sub Suit false
sub Suit false
impl Suit "ReflectionException: Suit is not an interface"
impl Suit "ReflectionException: Suit is not an interface"
impl Suit "ReflectionException: Suit is not an interface"
sub object true
sub object true
sub object true
sub object self false
sub object self false
sub object self false
sub enum true
sub enum true
sub enum true
sub interface true
sub interface true
sub interface true
sub interface self true
sub interface self true
sub interface self true
grand true
grand true
grand true
missing autoload Missing
"ReflectionException: Class \"Missing\" does not exist"
missing autoload Missing
"ReflectionException: Class \"Missing\" does not exist"
missing autoload Missing
"ReflectionException: Class \"Missing\" does not exist"
missing interface autoload Missing
"ReflectionException: Interface \"Missing\" does not exist"
missing interface autoload Missing
"ReflectionException: Interface \"Missing\" does not exist"
missing interface autoload Missing
"ReflectionException: Interface \"Missing\" does not exist"
late autoload Late
false
late false
late false
late below true
late below true
late below true
wrong "TypeError: ReflectionClass::isSubclassOf(): Argument #1 ($class) must be of type ReflectionClass|string, stdClass given"
wrong "TypeError: ReflectionClass::isSubclassOf(): Argument #1 ($class) must be of type ReflectionClass|string, stdClass given"
wrong "TypeError: ReflectionClass::isSubclassOf(): Argument #1 ($class) must be of type ReflectionClass|string, stdClass given"
count "ArgumentCountError: ReflectionClass::isSubclassOf() expects exactly 1 argument, 0 given"
count "ArgumentCountError: ReflectionClass::isSubclassOf() expects exactly 1 argument, 0 given"
count "ArgumentCountError: ReflectionClass::isSubclassOf() expects exactly 1 argument, 0 given"
instance Child true
instance Child true
instance Child true
instance GrandChild true
instance GrandChild true
instance GrandChild true
instance Other false
instance Other false
instance Other false
instance stdClass false
instance stdClass false
instance stdClass false
instance Suit false
instance Suit false
instance Suit false
instance wrong "TypeError: ReflectionClass::isInstance(): Argument #1 ($object) must be of type object, string given"
instance wrong "TypeError: ReflectionClass::isInstance(): Argument #1 ($object) must be of type object, string given"
instance wrong "TypeError: ReflectionClass::isInstance(): Argument #1 ($object) must be of type object, string given"
Child::id
true
1
1
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
50
Child::id
true
50
50
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
51
GrandChild::id
true
1
1
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
50
GrandChild::id
true
50
50
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
51
Hooked::id
true
1
1
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
50
Hooked::id
true
50
50
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
51
Magic::id
true
1
1
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
50
Magic::id
true
50
50
false
null
"TypeError: Cannot assign string to property Base::$id of type int"
null
51
Other::id
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Other::id
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Child::label
true
null
null
false
null
null
null
"50"
Child::label
true
"50"
"50"
false
null
null
null
"51"
GrandChild::label
true
null
null
false
null
null
null
"50"
GrandChild::label
true
"50"
"50"
false
null
null
null
"51"
Hooked::label
true
null
null
false
null
null
null
"50"
Hooked::label
true
"50"
"50"
false
null
null
null
"51"
Magic::label
true
null
null
false
null
null
null
"50"
Magic::label
true
"50"
"50"
false
null
null
null
"51"
Other::label
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Other::label
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Child::loose
true
"base"
"base"
false
null
null
null
50
Child::loose
true
50
50
false
null
null
null
51
GrandChild::loose
true
"base"
"base"
false
null
null
null
50
GrandChild::loose
true
50
50
false
null
null
null
51
Hooked::loose
true
"hooked"
null
false
set hook
null
set hook
null
null
"hooked"
Hooked::loose
true
"hooked"
50
false
set hook
null
set hook
null
null
"hooked"
Magic::loose
true
"base"
"base"
false
null
null
null
50
Magic::loose
true
50
50
false
null
null
null
51
Other::loose
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Other::loose
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Child::once
false
"Error: Typed property Base::$once must not be accessed before initialization"
"Error: Typed property Base::$once must not be accessed before initialization"
false
null
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Child::once
true
40
40
false
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
GrandChild::once
false
"Error: Typed property Base::$once must not be accessed before initialization"
"Error: Typed property Base::$once must not be accessed before initialization"
false
null
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
GrandChild::once
true
40
40
false
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Hooked::once
false
"Error: Typed property Base::$once must not be accessed before initialization"
"Error: Typed property Base::$once must not be accessed before initialization"
false
null
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Hooked::once
true
40
40
false
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Magic::once
false
"Error: Typed property Base::$once must not be accessed before initialization"
"Error: Typed property Base::$once must not be accessed before initialization"
false
null
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Magic::once
true
40
40
false
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
"Error: Cannot modify readonly property Base::$once"
40
Other::once
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
Other::once
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"ReflectionException: Given object is not an instance of the class this property was declared in"
"TypeError: ReflectionProperty::isLazy(): Argument #1 ($object) must be of type Base, Other given"
3 7
through through
false
null
"again"
across GrandChild "base"
across GrandChild "base"
across GrandChild "base"
across Hooked "hooked"
across Hooked "hooked"
across Hooked "hooked"
across Magic "base"
across Magic "base"
across Magic "base"
Made
object(Made)#4 (1) {
  ["list"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["unset"]=>
  uninitialized(int)
}
Made
object(Made)#4 (1) {
  ["list"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["unset"]=>
  uninitialized(int)
}
Made
object(Made)#4 (1) {
  ["list"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["unset"]=>
  uninitialized(int)
}
Counted
destroyed
Counted
destroyed
Counted
destroyed
Error: Cannot instantiate abstract class Base
Error: Cannot instantiate abstract class Base
Error: Cannot instantiate abstract class Base
Error: Cannot instantiate interface Shape
Error: Cannot instantiate interface Shape
Error: Cannot instantiate interface Shape
Error: Cannot instantiate enum Suit
Error: Cannot instantiate enum Suit
Error: Cannot instantiate enum Suit
Error: Cannot instantiate trait Helper
Error: Cannot instantiate trait Helper
Error: Cannot instantiate trait Helper
ArrayObject
ArrayObject
ArrayObject
ReflectionException: Class Generator is an internal class marked as final that cannot be instantiated without invoking its constructor
ReflectionException: Class Generator is an internal class marked as final that cannot be instantiated without invoking its constructor
ReflectionException: Class Generator is an internal class marked as final that cannot be instantiated without invoking its constructor
Exception
Exception
Exception
declaring "Base"
declaring "Base"
declaring "Base"
declaring trait "Helping"
declaring trait "Helping"
declaring trait "Helping"
declaring enum "ReflectionEnum"
declaring enum "ReflectionEnum"
declaring enum "ReflectionEnum"
declaring closure "Closure"
declaring closure "Closure"
declaring closure "Closure"
counts [4,1,false]
counts [4,1,false]
counts [4,1,false]
default a "ReflectionException: Internal error: Failed to retrieve the default value"
default a "ReflectionException: Internal error: Failed to retrieve the default value"
default a "ReflectionException: Internal error: Failed to retrieve the default value"
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
default options {"a":[1,2]}
default options {"a":[1,2]}
default options {"a":[1,2]}
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
default f 1
default f 1
default f 1
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
default c 8
default c 8
default c 8
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
function ["ReflectionMethod","describe","Base"]
[{"a":[1,2,3]},{"a":[1,2]}]
closure function "kept"
closure function "kept"
closure function "kept"
names [["Shape","Named"],[],["Helper"],["Shape"]]
names [["Shape","Named"],[],["Helper"],["Shape"]]
names [["Shape","Named"],[],["Helper"],["Shape"]]
source [true,14,14,"\/** Child doc *\/",false,false]
source [true,14,14,"\/** Child doc *\/",false,false]
source [true,14,14,"\/** Child doc *\/",false,false]
internal [false,"SPL",false,false]
internal [false,"SPL",false,false]
internal [false,"SPL",false,false]
constant ["SIDES",true,false,1,"Shape",false,false]
constant ["SIDES",true,false,1,"Shape",false,false]
constant ["SIDES",true,false,1,"Shape",false,false]
flags [true,false,false,false,false,false,true,false,false,true,false,false]
flags [true,false,false,false,false,false,true,false,false,true,false,false]
flags [true,false,false,false,false,false,true,false,false,true,false,false]
extra "ArgumentCountError: ReflectionProperty::isProtected() expects exactly 0 arguments, 1 given"
extra "ArgumentCountError: ReflectionProperty::isProtected() expects exactly 0 arguments, 1 given"
extra "ArgumentCountError: ReflectionProperty::isProtected() expects exactly 0 arguments, 1 given"
