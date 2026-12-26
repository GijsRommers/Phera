<?php
// `get_class_methods()` and `ReflectionClass::getMethods()` list a class's
// table: its own methods, those of its traits, the parent's others, what the
// traits still require, what the interfaces still require.
function listed($class) {
    $name = is_object($class) ? 'object' : $class;
    echo "$name: ", implode(' ', get_class_methods($class)), "\n";
    foreach ((new ReflectionClass($class))->getMethods() as $method) {
        echo '  ', implode(' ', Reflection::getModifierNames($method->getModifiers())), ' ',
            strstr($method->class . "\0", "\0", true), '::', $method->name, "\n";
    }
}
interface One { function oneA(); function shared(); }
interface Two extends One { function twoA(); }
interface Three { function threeA(); function shared(); }
interface Four extends Three, Two { function fourA(); }
interface Joined extends One, Three { function shared(); }
trait Inner { function innerB() {} function innerA() {} abstract function needsInner(); }
trait Outer {
    use Inner;
    function outerA() {} abstract function needsOuter(); private function hidden() {} static function make() {}
}
trait Other { function otherB() {} final protected function otherA() {} abstract function own1(); function p1() {} }
trait Later { abstract function p1(); abstract function later(); function after() {} abstract protected function g2(); }
class Grand { function g1() {} function g2() {} private function secret() {} protected function family() {} }
class Base extends Grand { function p1() {} function g2() {} function needsOuter() {} private function pp() {} static function build() {} }
abstract class Middle extends Base implements Four {
    use Other, Outer { outerA as aliased; otherB as protected; outerA as private again; Outer::innerA as protected innerToo; }
    function own2() {} function own1() {} function g1() {}
}
class Leaf extends Middle {
    function needsInner() {} function threeA() {} function fourA() {} function twoA() {} function oneA() {} function shared() {}
    public function otherB() {}
}
abstract class Alone implements Two, Three { use Inner; function z() {} function __toString(): string { return ''; } }
abstract class Requires extends Base { use Later; function l() {} }
abstract class Overlap extends Requires implements One, Two { use Inner, Later { Later::after as innerA2; } }
abstract class Abstracts { abstract function b(); abstract protected function a(); function c() {} }
abstract class Partly extends Abstracts { use Inner; function a() {} function needsInner() {} function n() {} }
enum Suit: string implements Three {
    use Other;
    case X = 'x';
    function threeA() {} function shared() {} function own1() {}
}
enum Unit { use Outer; function needsInner() {} function needsOuter() {} }
class Empties extends Leaf {}
class Constructed { function a() {} function __construct() {} function __destruct() {} function __call($n, $a) {} static function __callStatic($n, $a) {} }
abstract class Lazy implements Iterator, Countable { function key(): mixed { return 1; } }
abstract class Lists implements IteratorAggregate, ArrayAccess { use Inner; function offsetSet($o, $v): void {} }
foreach (['Two', 'Four', 'Joined', 'Inner', 'Outer', 'Other', 'Later', 'Grand', 'Base', 'Middle', 'Leaf', 'Alone',
    'Requires', 'Overlap', 'Abstracts', 'Partly', 'Suit', 'Unit', 'Empties', 'Constructed', 'Lazy', 'Lists'] as $class) {
    listed($class);
}
listed(new class extends Base implements One {
    use Inner;
    function oneA() {} function shared() {} function needsInner() {}
});
listed(new Leaf);
echo count((new ReflectionClass('Leaf'))->getMethods(ReflectionMethod::IS_PRIVATE)), "\n";
foreach ((new ReflectionClass('Leaf'))->getMethods(ReflectionMethod::IS_STATIC | ReflectionMethod::IS_FINAL) as $method) { echo $method->name, "\n"; }
