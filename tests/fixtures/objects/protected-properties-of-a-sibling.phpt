--TEST--
A protected property that a sibling class declares again
--FILE--
<?php
// A protected member belongs to the class that declared it first: a class
// beside the one that declares it again may use it too.
class Shape {
    protected $area = 1;
    protected int $count = 1;
    protected static $made = 'shape';
    protected const NAME = 'shape';
    public protected(set) int $size = 1;
    protected $width { get => 10; }
    protected function draw() { return 'shape'; }
}
class Square extends Shape {
    static function look(Shape $other): void {
        $tries = [
            'read' => fn() => $other->area,
            'isset' => fn() => isset($other->area),
            '??' => fn() => $other->area ?? 'none',
            'write' => fn() => [$other->area = 2, $other->area],
            '+=' => fn() => [$other->area += 2, $other->area],
            '++' => fn() => [$other->count++, $other->count],
            'type' => fn() => $other->count = 'many',
            'append' => fn() => [$other->area = [], $other->area['a'][] = 1, $other->area],
            'by name' => function () use ($other) { $name = 'area'; return $other->$name; },
            'reference' => function () use ($other) { $area = &$other->area; $area = 5; return $other->area; },
            'hook' => fn() => $other->width,
            'set visibility' => fn() => [$other->size = 7, $other->size],
            'object vars' => fn() => get_object_vars($other),
            'class vars' => fn() => get_class_vars($other::class),
            'foreach' => function () use ($other) { $names = []; foreach ($other as $name => $_) $names[] = $name; return $names; },
            'unset' => function () use ($other) { unset($other->area); return isset($other->area); },
            'static' => fn() => $other::$made,
            'static write' => fn() => [$other::$made = 'new', $other::$made],
            'static isset' => fn() => isset($other::$made),
            'constant' => fn() => $other::NAME,
            'method' => fn() => $other->draw(),
            'its own' => fn() => $other->own,
        ];
        foreach ($tries as $name => $try) {
            // Twice: the second time finds what the first one looked up.
            for ($i = 0; $i < 2; $i++) {
                try { $result = json_encode($try()); } catch (Error $error) { $result = $error::class . ': ' . $error->getMessage(); }
                echo $name, ': ', $result, "\n";
            }
        }
    }
}
class Circle extends Shape {
    protected $area = 3;
    protected int $count = 3;
    protected static $made = 'circle';
    protected const NAME = 'circle';
    public protected(set) int $size = 3;
    protected $width { get => 30; }
    protected $own = 'circle';
    protected function draw() { return 'circle'; }
}
class Disc extends Circle {
    protected $area = 4;
    protected static $made = 'disc';
}
class Other {
    static function look($shape) { return isset($shape->area) ? 'visible' : 'hidden'; }
}
foreach ([Circle::class, Disc::class] as $class) {
    echo "== $class\n";
    Square::look(new $class);
    echo 'another class: ', Other::look(new $class), "\n";
}
--EXPECT--
== Circle
read: 3
read: 3
isset: true
isset: true
??: 3
??: 3
write: [2,2]
write: [2,2]
+=: [4,4]
+=: [6,6]
++: [3,4]
++: [4,5]
type: TypeError: Cannot assign string to property Circle::$count of type int
type: TypeError: Cannot assign string to property Circle::$count of type int
append: [[],1,{"a":[1]}]
append: [[],1,{"a":[1]}]
by name: {"a":[1]}
by name: {"a":[1]}
reference: 5
reference: 5
hook: 30
hook: 30
set visibility: [7,7]
set visibility: [7,7]
object vars: {"area":5,"count":5,"size":7,"width":30}
object vars: {"area":5,"count":5,"size":7,"width":30}
class vars: {"size":3}
class vars: {"size":3}
foreach: ["area","count","size","width"]
foreach: ["area","count","size","width"]
unset: false
unset: false
static: "circle"
static: "circle"
static write: ["new","new"]
static write: ["new","new"]
static isset: true
static isset: true
constant: Error: Cannot access protected constant Circle::NAME
constant: Error: Cannot access protected constant Circle::NAME
method: "circle"
method: "circle"
its own: Error: Cannot access protected property Circle::$own
its own: Error: Cannot access protected property Circle::$own
another class: hidden
== Disc
read: 4
read: 4
isset: true
isset: true
??: 4
??: 4
write: [2,2]
write: [2,2]
+=: [4,4]
+=: [6,6]
++: [3,4]
++: [4,5]
type: TypeError: Cannot assign string to property Circle::$count of type int
type: TypeError: Cannot assign string to property Circle::$count of type int
append: [[],1,{"a":[1]}]
append: [[],1,{"a":[1]}]
by name: {"a":[1]}
by name: {"a":[1]}
reference: 5
reference: 5
hook: 30
hook: 30
set visibility: [7,7]
set visibility: [7,7]
object vars: {"area":5,"count":5,"size":7,"width":30}
object vars: {"area":5,"count":5,"size":7,"width":30}
class vars: {"size":3}
class vars: {"size":3}
foreach: ["area","count","size","width"]
foreach: ["area","count","size","width"]
unset: false
unset: false
static: "disc"
static: "disc"
static write: ["new","new"]
static write: ["new","new"]
static isset: true
static isset: true
constant: Error: Cannot access protected constant Disc::NAME
constant: Error: Cannot access protected constant Disc::NAME
method: "circle"
method: "circle"
its own: Error: Cannot access protected property Disc::$own
its own: Error: Cannot access protected property Disc::$own
another class: hidden
