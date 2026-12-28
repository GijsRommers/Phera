--TEST--
static::$name when a closure hands on a called class of another family
--FILE--
<?php
class A {
    public static $x = 'A';
    public static $n = 1;
    public static $list = ['k' => 'a'];
    static function read() { return static::$x; }
    static function own() { return self::$x; }
    static function set($value) { static::$x = $value; }
    static function add($value) { static::$n += $value; static::$n++; return static::$n; }
    static function join($value) { static::$x .= $value; return static::$x; }
    static function put($key, $value) { static::$list[$key] = $value; return static::$list[$key]; }
    static function has($key) { return [isset(static::$list[$key]), static::$list[$key] ?? 'none']; }
    static function drop($key) { unset(static::$list[$key]); return count(static::$list); }
    static function hop() { return self::read(); }
    static function hops($value) { self::set($value); return self::hop(); }
    static function many($rounds) { for ($i = 0, $all = ''; $i < $rounds; $i++) { static::$n += 1; $all .= static::$x; } return $all . static::$n; }
    static function steps() { yield static::$x; yield static::$n; }
    static function &reference() { return static::$x; }
    static function late() { return fn() => static::$x; }
}
class Child extends A {
    static function up() { return parent::read(); }
    static function upSet($value) { parent::set($value); return parent::hop(); }
}
class Again extends A { public static $x = 'Again'; }
class B { public static $x = 'B'; public static $n = 100; public static $list = ['k' => 'b', 'only' => 'B']; }
class Closed { private static $x = 'closed'; protected static $n = 7; }
class Bare {}
function show($label, callable $run) {
    try { echo $label, ': ', json_encode($run()), "\n"; } catch (Error $e) { echo $label, ': ', get_class($e), ' ', $e->getMessage(), "\n"; }
}
function values() { echo '  now ', json_encode([A::$x, A::$n, A::$list, B::$x, B::$n, B::$list, Again::$x]), "\n"; }
function round_of($objects) {
    foreach ($objects as [$object, $scope]) {
        $as = $object::class . " as $scope";
        $bind = fn(Closure $body) => $body->bindTo($object, $scope);
        show("$as read", $bind(function () { return self::read(); }));
        show("$as own", $bind(function () { return self::own(); }));
        show("$as set", $bind(function () { self::set('set'); return self::read(); }));
        show("$as add", $bind(function () { return [self::add(2), self::add(3)]; }));
        show("$as join", $bind(function () { return self::join('+'); }));
        show("$as put", $bind(function () { return self::put('k', 'put'); }));
        show("$as has", $bind(function () { return [self::has('k'), self::has('only'), self::has('x')]; }));
        if (property_exists($object, 'list')) show("$as drop", $bind(function () { return self::drop('only'); }));
        show("$as hop", $bind(function () { return self::hop(); }));
        show("$as hops", $bind(function () { return self::hops('hops'); }));
        show("$as many", $bind(function () { return self::many(4); }));
        show("$as steps", $bind(function () { return iterator_to_array(self::steps()); }));
        show("$as reference", $bind(function () { $held = &self::reference(); $held .= '&'; return self::read(); }));
        show("$as late", $bind(function () { return self::late()(); }));
        if ($scope === 'Child') {
            show("$as parent read", $bind(function () { return parent::read(); }));
            show("$as parent set", $bind(function () { parent::set('parent'); return parent::hop(); }));
            show("$as up", $bind(function () { return [self::up(), self::upSet('up')]; }));
        }
        values();
    }
}
echo "-- one read and one write\n";
echo A::read();
$read = function () { return self::read(); };
echo $read->bindTo(new B, A::class)(), "\n";
A::set('a');
$write = function () { self::set('b'); };
$write->bindTo(new B, A::class)();
echo A::$x, B::$x, "\n";
echo "-- the classes themselves, so that every read has run\n";
for ($i = 0; $i < 2; $i++) {
    show('A', fn() => [A::read(), A::hop(), A::add(1), A::has('k'), A::many(2)]);
    show('Child', fn() => [Child::up(), Child::upSet('A'), Child::read()]);
    show('Again', fn() => [Again::read(), Again::hop()]);
}
values();
echo "-- called classes that are not below the scope\n";
round_of([
    [new B, A::class], [new B, Child::class], [new Closed, A::class], [new Bare, A::class],
    [new A, Child::class], [new Again, Child::class], [new Child, A::class], [new Again, A::class], [new B, A::class],
]);
echo "-- the classes themselves again\n";
show('A', fn() => [A::read(), A::hop(), A::add(1), A::has('k'), A::many(2)]);
show('Child', fn() => [Child::up(), Child::upSet('A'), Child::read()]);
show('Again', fn() => [Again::read(), Again::hop()]);
values();
echo "-- bound by call() and by a function\n";
show('call', fn() => (function () { return self::$x; })->call(new B));
show('map', fn() => array_map((function ($value) { self::set($value); return self::read(); })->bindTo(new B, A::class), ['one', 'two']));
values();
echo "-- a file and eval() in the closure, without a method call\n";
class X { public static $x = 'X'; }
class Y { public static $x = 'Y'; }
class Hidden { private static $x = 'hidden'; }
$file = tempnam(sys_get_temp_dir(), 'late');
file_put_contents($file, '<?php $all = ""; for ($i = 0; $i < 3; $i++) $all .= static::$x; return [static::class, self::class, static::$x, self::$x, $all];');
$written = tempnam(sys_get_temp_dir(), 'late');
file_put_contents($written, '<?php static::$x .= "+"; static::$x = static::$x . "!"; return [X::$x, Y::$x];');
$include = function () use ($file) { return include $file; };
$write = function () use ($written) { return include $written; };
$eval = function () { return eval('return [static::class, static::$x, isset(static::$x)];'); };
for ($i = 0; $i < 2; $i++) {
    foreach ([new X, new Y, new Hidden, new X] as $object) {
        show('include as ' . $object::class, $include->bindTo($object, X::class));
        show('write as ' . $object::class, $write->bindTo($object, X::class));
        show('eval as ' . $object::class, $eval->bindTo($object, X::class));
    }
}
class Loads { public static $x = 'loads'; static function load($file) { return include $file; } }
class LoadsToo extends Loads { public static $x = 'loads too'; }
show('method', fn() => [Loads::load($file), LoadsToo::load($file), Loads::load($file)]);
show('forwarded', (function () use ($file) { return self::load($file); })->bindTo(new Y, Loads::class));
unlink($file);
unlink($written);
--EXPECT--
-- one read and one write
AB
ab
-- the classes themselves, so that every read has run
A: ["a","a",3,[true,"a"],"aa5"]
Child: ["a","A","A"]
Again: ["Again","Again"]
A: ["A","A",7,[true,"a"],"AA9"]
Child: ["A","A","A"]
Again: ["Again","Again"]
  now ["A",9,{"k":"a"},"b",100,{"k":"b","only":"B"},"Again"]
-- called classes that are not below the scope
B as A read: "b"
B as A own: "A"
B as A set: "set"
B as A add: [103,107]
B as A join: "set+"
B as A put: "put"
B as A has: [[true,"put"],[true,"B"],[false,"none"]]
B as A drop: 1
B as A hop: "set+"
B as A hops: "hops"
B as A many: "hopshopshopshops111"
B as A steps: ["hops",111]
B as A reference: "hops&"
B as A late: "hops&"
  now ["A",9,{"k":"a"},"hops&",111,{"k":"put"},"Again"]
B as Child read: "hops&"
B as Child own: "A"
B as Child set: "set"
B as Child add: [114,118]
B as Child join: "set+"
B as Child put: "put"
B as Child has: [[true,"put"],[false,"none"],[false,"none"]]
B as Child drop: 1
B as Child hop: "set+"
B as Child hops: "hops"
B as Child many: "hopshopshopshops122"
B as Child steps: ["hops",122]
B as Child reference: "hops&"
B as Child late: "hops&"
B as Child parent read: "hops&"
B as Child parent set: "parent"
B as Child up: ["parent","up"]
  now ["A",9,{"k":"a"},"up",122,{"k":"put"},"Again"]
Closed as A read: Closed as A read: Error Cannot access private property Closed::$x
Closed as A own: "A"
Closed as A set: Closed as A set: Error Cannot access private property Closed::$x
Closed as A add: Closed as A add: Error Cannot access protected property Closed::$n
Closed as A join: Closed as A join: Error Cannot access private property Closed::$x
Closed as A put: Closed as A put: Error Access to undeclared static property Closed::$list
Closed as A has: [[false,"none"],[false,"none"],[false,"none"]]
Closed as A hop: Closed as A hop: Error Cannot access private property Closed::$x
Closed as A hops: Closed as A hops: Error Cannot access private property Closed::$x
Closed as A many: Closed as A many: Error Cannot access protected property Closed::$n
Closed as A steps: Closed as A steps: Error Cannot access private property Closed::$x
Closed as A reference: Closed as A reference: Error Cannot access private property Closed::$x
Closed as A late: Closed as A late: Error Cannot access private property Closed::$x
  now ["A",9,{"k":"a"},"up",122,{"k":"put"},"Again"]
Bare as A read: Bare as A read: Error Access to undeclared static property Bare::$x
Bare as A own: "A"
Bare as A set: Bare as A set: Error Access to undeclared static property Bare::$x
Bare as A add: Bare as A add: Error Access to undeclared static property Bare::$n
Bare as A join: Bare as A join: Error Access to undeclared static property Bare::$x
Bare as A put: Bare as A put: Error Access to undeclared static property Bare::$list
Bare as A has: [[false,"none"],[false,"none"],[false,"none"]]
Bare as A hop: Bare as A hop: Error Access to undeclared static property Bare::$x
Bare as A hops: Bare as A hops: Error Access to undeclared static property Bare::$x
Bare as A many: Bare as A many: Error Access to undeclared static property Bare::$n
Bare as A steps: Bare as A steps: Error Access to undeclared static property Bare::$x
Bare as A reference: Bare as A reference: Error Access to undeclared static property Bare::$x
Bare as A late: Bare as A late: Error Access to undeclared static property Bare::$x
  now ["A",9,{"k":"a"},"up",122,{"k":"put"},"Again"]
A as Child read: "A"
A as Child own: "A"
A as Child set: "set"
A as Child add: [12,16]
A as Child join: "set+"
A as Child put: "put"
A as Child has: [[true,"put"],[false,"none"],[false,"none"]]
A as Child drop: 1
A as Child hop: "set+"
A as Child hops: "hops"
A as Child many: "hopshopshopshops20"
A as Child steps: ["hops",20]
A as Child reference: "hops&"
A as Child late: "hops&"
A as Child parent read: "hops&"
A as Child parent set: "parent"
A as Child up: ["parent","up"]
  now ["up",20,{"k":"put"},"up",122,{"k":"put"},"Again"]
Again as Child read: "Again"
Again as Child own: "up"
Again as Child set: "set"
Again as Child add: [23,27]
Again as Child join: "set+"
Again as Child put: "put"
Again as Child has: [[true,"put"],[false,"none"],[false,"none"]]
Again as Child drop: 1
Again as Child hop: "set+"
Again as Child hops: "hops"
Again as Child many: "hopshopshopshops31"
Again as Child steps: ["hops",31]
Again as Child reference: "hops&"
Again as Child late: "hops&"
Again as Child parent read: "hops&"
Again as Child parent set: "parent"
Again as Child up: ["parent","up"]
  now ["up",31,{"k":"put"},"up",122,{"k":"put"},"up"]
Child as A read: "up"
Child as A own: "up"
Child as A set: "set"
Child as A add: [34,38]
Child as A join: "set+"
Child as A put: "put"
Child as A has: [[true,"put"],[false,"none"],[false,"none"]]
Child as A drop: 1
Child as A hop: "set+"
Child as A hops: "hops"
Child as A many: "hopshopshopshops42"
Child as A steps: ["hops",42]
Child as A reference: "hops&"
Child as A late: "hops&"
  now ["hops&",42,{"k":"put"},"up",122,{"k":"put"},"up"]
Again as A read: "up"
Again as A own: "hops&"
Again as A set: "set"
Again as A add: [45,49]
Again as A join: "set+"
Again as A put: "put"
Again as A has: [[true,"put"],[false,"none"],[false,"none"]]
Again as A drop: 1
Again as A hop: "set+"
Again as A hops: "hops"
Again as A many: "hopshopshopshops53"
Again as A steps: ["hops",53]
Again as A reference: "hops&"
Again as A late: "hops&"
  now ["hops&",53,{"k":"put"},"up",122,{"k":"put"},"hops&"]
B as A read: "up"
B as A own: "hops&"
B as A set: "set"
B as A add: [125,129]
B as A join: "set+"
B as A put: "put"
B as A has: [[true,"put"],[false,"none"],[false,"none"]]
B as A drop: 1
B as A hop: "set+"
B as A hops: "hops"
B as A many: "hopshopshopshops133"
B as A steps: ["hops",133]
B as A reference: "hops&"
B as A late: "hops&"
  now ["hops&",53,{"k":"put"},"hops&",133,{"k":"put"},"hops&"]
-- the classes themselves again
A: ["hops&","hops&",55,[true,"put"],"hops&hops&57"]
Child: ["hops&","A","A"]
Again: ["hops&","hops&"]
  now ["A",57,{"k":"put"},"hops&",133,{"k":"put"},"hops&"]
-- bound by call() and by a function
call: "hops&"
map: ["one","two"]
  now ["A",57,{"k":"put"},"two",133,{"k":"put"},"hops&"]
-- a file and eval() in the closure, without a method call
include as X: ["X","X","X","X","XXX"]
write as X: ["X+!","Y"]
eval as X: ["X","X+!",true]
include as Y: ["Y","X","Y","X+!","YYY"]
write as Y: ["X+!","Y+!"]
eval as Y: ["Y","Y+!",true]
include as Hidden: include as Hidden: Error Cannot access private property Hidden::$x
write as Hidden: write as Hidden: Error Cannot access private property Hidden::$x
eval as Hidden: eval as Hidden: Error Cannot access private property Hidden::$x
include as X: ["X","X","X+!","X+!","X+!X+!X+!"]
write as X: ["X+!+!","Y+!"]
eval as X: ["X","X+!+!",true]
include as X: ["X","X","X+!+!","X+!+!","X+!+!X+!+!X+!+!"]
write as X: ["X+!+!+!","Y+!"]
eval as X: ["X","X+!+!+!",true]
include as Y: ["Y","X","Y+!","X+!+!+!","Y+!Y+!Y+!"]
write as Y: ["X+!+!+!","Y+!+!"]
eval as Y: ["Y","Y+!+!",true]
include as Hidden: include as Hidden: Error Cannot access private property Hidden::$x
write as Hidden: write as Hidden: Error Cannot access private property Hidden::$x
eval as Hidden: eval as Hidden: Error Cannot access private property Hidden::$x
include as X: ["X","X","X+!+!+!","X+!+!+!","X+!+!+!X+!+!+!X+!+!+!"]
write as X: ["X+!+!+!+!","Y+!+!"]
eval as X: ["X","X+!+!+!+!",true]
method: [["Loads","Loads","loads","loads","loadsloadsloads"],["LoadsToo","Loads","loads too","loads","loads tooloads tooloads too"],["Loads","Loads","loads","loads","loadsloadsloads"]]
forwarded: ["Y","Loads","Y+!+!","loads","Y+!+!Y+!+!Y+!+!"]
