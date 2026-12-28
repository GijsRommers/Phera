<?php
// Calls that reach one of a few bodies, whatever class the object is of, and
// classes the build did not see, for which none of that holds.

interface Shape {
    public function area($scale);
}
abstract class Base implements Shape {
    public $side = 2;
    public static function make() {
        return new static;
    }
    public static function label() {
        return 'base';
    }
    public function area($scale) {
        return $this->side * $scale;
    }
    public function describe() {
        return static::label() . ' ' . static::tag() . ' ' . $this->area(1) . ' ' . $this->deep($this);
    }
    public static function tag() {
        return static::class;
    }
    public function deep(self $other) {
        return $other->area(10);
    }
}
class A extends Base {}
class B extends Base {}
class C extends Base {}
class D extends Base {}
class E extends Base {}
class Round extends Base {
    public function area($scale) {
        return $this->side * $this->side * $scale;
    }
}
class Flat implements Shape {
    public function area($scale) {
        return 0;
    }
}
enum Unit implements Shape {
    case One;
    public function area($scale) {
        return "unit $scale";
    }
}

function measure(Shape $shape, $scale) {
    return $shape->area($scale);
}
function measure_base(Base $shape) {
    return $shape->area(3) . ',' . $shape->describe();
}
function maybe(?Base $shape) {
    try {
        return $shape->area(5);
    } catch (Error $e) {
        return $e->getMessage();
    }
}
function shapes() {
    return [new A, new B, new C, new D, new E, new Round, new Flat];
}

function round_trip() {
    foreach (shapes() as $shape) {
        echo measure($shape, 2), ' ';
        if ($shape instanceof Base) {
            echo measure_base($shape), ' ', maybe($shape), ' ', get_class($shape::make()), "\n";
        }
    }
    echo measure(Unit::One, 4), ' ', maybe(null), "\n";
}
round_trip();

// A subclass with its own methods, seen by nobody before it runs.
eval('class Late extends A {
    public static function label() { return "late"; }
    public function area($scale) { return "late $scale"; }
}
class Quiet extends Round {}
class Other implements Shape { public function area($scale) { return "other $scale"; } }');
foreach ([new Late, new Quiet] as $shape) {
    echo measure($shape, 2), ' ', measure_base($shape), ' ', maybe($shape), "\n";
}
echo measure(new Other, 6), "\n";
round_trip();

class Locked {
    private static function secret() {
        return 'locked';
    }
    protected static function open() {
        return 'open';
    }
    public static function ask() {
        return static::open() . ' ' . static::secret();
    }
}
class Opened extends Locked {
    private static function secret() {
        return 'opened';
    }
}
foreach (['Locked', 'Opened'] as $class) {
    try {
        echo $class::ask(), "\n";
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
