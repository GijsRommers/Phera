--TEST--
static::$name in methods that several classes share
--FILE--
<?php
class Base {
    public static $name = 'base';
    protected static $map = ['k' => ['a' => 1], 'n' => null];
    private static $own = 'base own';
    public static ?string $typed;
    public static int $count = 0;
    static function name() { return static::$name; }
    static function has($key) { return isset(static::$map[$key]); }
    static function deep($key) { return static::$map[$key]['a'] ?? 'none'; }
    static function whole() { return static::$map ?? 'null'; }
    static function put($key, $value) { static::$map[$key] = $value; }
    static function rename($name) { static::$name = $name; }
    static function append() { static::$name .= '+'; return static::$name; }
    static function count() { static::$count++; static::$count += 2; return static::$count; }
    static function own() { return static::$own; }
    static function typed() { return static::$typed; }
    static function &reference() { return static::$name; }
    function here() { return static::$name . '/' . self::$name; }
    static function late() { return [fn() => static::$name, function () { return static::$name . isset(static::$map['k']); }, fn() => self::$name, fn($k) => self::$map[$k] ?? 'no']; }
}
class Same extends Base {}
class Other extends Base {}
function show($label, callable $read) {
    try { echo $label, ': ', json_encode($read()), "\n"; } catch (Error $e) { echo $label, ': ', get_class($e), ' ', $e->getMessage(), "\n"; }
}
function round_of(array $classes) {
    foreach ($classes as $class) {
        for ($i = 0; $i < 3; $i++) {
            show("$class name", fn() => $class::name());
            show("$class has", fn() => [$class::has('k'), $class::has('n'), $class::has('x')]);
            show("$class deep", fn() => [$class::deep('k'), $class::deep('n'), $class::deep('x')]);
            show("$class own", fn() => $class::own());
            show("$class typed", fn() => $class::typed());
            show("$class here", fn() => (new $class)->here());
            show("$class count", fn() => $class::count());
            foreach ($class::late() as $at => $closure) show("$class closure $at", fn() => $closure('k'));
        }
        $class::put('k', ['a' => $class]);
        show("$class put", fn() => $class::whole());
        show("$class append", fn() => $class::append());
    }
}
round_of(['Base', 'Same', 'Other']);
Same::rename('renamed by same');
show('shared', fn() => [Base::name(), Same::name(), Other::name(), Base::$name]);

echo "-- classes that declare them again, after the reads above\n";
if (Base::name()) {
    class Again extends Base {
        public static $name = 'again';
        protected static $map = ['k' => ['a' => 'again']];
        public static int $count = 100;
        public static ?string $typed = 'set';
    }
    class Below extends Again {}
    class Hides extends Base { private static $own = 'hides own'; }
    class Opens extends Base { public static $own = 'opens own'; }
}
round_of(['Again', 'Base', 'Below', 'Same', 'Hides', 'Opens']);
Below::rename('renamed by below');
show('shared', fn() => [Base::name(), Same::name(), Again::name(), Below::name()]);

echo "-- from traits\n";
trait Counts {
    public static $made = 0; protected static $list = [];
    static function make() { static::$made++; static::$list[] = static::class; return [static::$made, static::$list]; }
    static function made() { return static::$made; }
}
class First { use Counts; }
class Second extends First {}
for ($i = 0; $i < 3; $i++) { show('First', fn() => First::make()); show('Second', fn() => Second::make()); }
class Third extends First { use Counts; }
for ($i = 0; $i < 3; $i++) { show('Third', fn() => Third::make()); show('First', fn() => First::made()); show('Second', fn() => Second::made()); show('Third', fn() => Third::made()); }

echo "-- references and closures of another class\n";
$held = &Base::reference();
$held = 'through a reference';
for ($i = 0; $i < 3; $i++) show('held', fn() => [Base::name(), Same::name(), Again::name()]);
Base::rename('written'); echo $held, "\n"; unset($held);
class Stranger { public static $name = 'stranger'; }
$closures = Base::late();
for ($i = 0; $i < 2; $i++) {
    foreach ([Base::class, Again::class, Stranger::class] as $class) {
        $bound = Closure::bind(function () { return [static::$name, self::$name]; }, null, $class);
        show("bound to $class", $bound);
        show("object of $class", Closure::bind(function () { return [static::$name, self::$name]; }, new $class, Base::class));
    }
}
Same::$typed = 'later';
show('typed', fn() => [Base::typed(), Same::typed(), Again::typed()]);
abstract class Lone { static function read() { return static::$missing; } }
class Has extends Lone { public static $missing = 'found'; }
for ($i = 0; $i < 3; $i++) { show('Has', fn() => Has::read()); show('Lone', fn() => Lone::read()); }
eval('class Fresh extends Same { public static $name = "fresh"; }');
show('fresh', fn() => [Fresh::name(), Same::name(), Base::name(), (new Fresh)->here()]);

echo "-- one closure body, called for class after class\n";
abstract class Reads {
    static function own($class, $scope) { return Closure::bind(fn() => [static::class, static::$own], null, $scope)->bindTo(null, $scope); }
    static function element($object, $scope) { return Closure::bind(fn($k) => static::$map[$k] ?? 'none', $object, $scope); }
}
for ($i = 0; $i < 2; $i++) {
    foreach ([Base::class, Hides::class, Opens::class, Same::class, Stranger::class, Counts::class] as $class) {
        show("own of $class", Reads::own($class, $class));
    }
    foreach ([[new Base, Base::class], [new Again, Base::class], [new Again, Stranger::class], [new Below, Again::class]] as [$object, $scope]) {
        show('map of ' . $object::class . " in $scope", fn() => Reads::element($object, $scope)('k'));
    }
}
--EXPECT--
Base name: "base"
Base has: [true,false,false]
Base deep: [1,"none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "base\/base"
Base count: 3
Base closure 0: "base"
Base closure 1: "base1"
Base closure 2: "base"
Base closure 3: {"a":1}
Base name: "base"
Base has: [true,false,false]
Base deep: [1,"none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "base\/base"
Base count: 6
Base closure 0: "base"
Base closure 1: "base1"
Base closure 2: "base"
Base closure 3: {"a":1}
Base name: "base"
Base has: [true,false,false]
Base deep: [1,"none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "base\/base"
Base count: 9
Base closure 0: "base"
Base closure 1: "base1"
Base closure 2: "base"
Base closure 3: {"a":1}
Base put: {"k":{"a":"Base"},"n":null}
Base append: "base+"
Same name: "base+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "base+\/base+"
Same count: 12
Same closure 0: "base+"
Same closure 1: "base+1"
Same closure 2: "base+"
Same closure 3: {"a":"Base"}
Same name: "base+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "base+\/base+"
Same count: 15
Same closure 0: "base+"
Same closure 1: "base+1"
Same closure 2: "base+"
Same closure 3: {"a":"Base"}
Same name: "base+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "base+\/base+"
Same count: 18
Same closure 0: "base+"
Same closure 1: "base+1"
Same closure 2: "base+"
Same closure 3: {"a":"Base"}
Same put: {"k":{"a":"Same"},"n":null}
Same append: "base++"
Other name: "base++"
Other has: [true,false,false]
Other deep: ["Same","none","none"]
Other own: "base own"
Other typed: Other typed: Error Typed static property Base::$typed must not be accessed before initialization
Other here: "base++\/base++"
Other count: 21
Other closure 0: "base++"
Other closure 1: "base++1"
Other closure 2: "base++"
Other closure 3: {"a":"Same"}
Other name: "base++"
Other has: [true,false,false]
Other deep: ["Same","none","none"]
Other own: "base own"
Other typed: Other typed: Error Typed static property Base::$typed must not be accessed before initialization
Other here: "base++\/base++"
Other count: 24
Other closure 0: "base++"
Other closure 1: "base++1"
Other closure 2: "base++"
Other closure 3: {"a":"Same"}
Other name: "base++"
Other has: [true,false,false]
Other deep: ["Same","none","none"]
Other own: "base own"
Other typed: Other typed: Error Typed static property Base::$typed must not be accessed before initialization
Other here: "base++\/base++"
Other count: 27
Other closure 0: "base++"
Other closure 1: "base++1"
Other closure 2: "base++"
Other closure 3: {"a":"Same"}
Other put: {"k":{"a":"Other"},"n":null}
Other append: "base+++"
shared: ["renamed by same","renamed by same","renamed by same","renamed by same"]
-- classes that declare them again, after the reads above
Again name: "again"
Again has: [true,false,false]
Again deep: ["again","none","none"]
Again own: "base own"
Again typed: "set"
Again here: "again\/renamed by same"
Again count: 103
Again closure 0: "again"
Again closure 1: "again1"
Again closure 2: "renamed by same"
Again closure 3: {"a":"Other"}
Again name: "again"
Again has: [true,false,false]
Again deep: ["again","none","none"]
Again own: "base own"
Again typed: "set"
Again here: "again\/renamed by same"
Again count: 106
Again closure 0: "again"
Again closure 1: "again1"
Again closure 2: "renamed by same"
Again closure 3: {"a":"Other"}
Again name: "again"
Again has: [true,false,false]
Again deep: ["again","none","none"]
Again own: "base own"
Again typed: "set"
Again here: "again\/renamed by same"
Again count: 109
Again closure 0: "again"
Again closure 1: "again1"
Again closure 2: "renamed by same"
Again closure 3: {"a":"Other"}
Again put: {"k":{"a":"Again"}}
Again append: "again+"
Base name: "renamed by same"
Base has: [true,false,false]
Base deep: ["Other","none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "renamed by same\/renamed by same"
Base count: 30
Base closure 0: "renamed by same"
Base closure 1: "renamed by same1"
Base closure 2: "renamed by same"
Base closure 3: {"a":"Other"}
Base name: "renamed by same"
Base has: [true,false,false]
Base deep: ["Other","none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "renamed by same\/renamed by same"
Base count: 33
Base closure 0: "renamed by same"
Base closure 1: "renamed by same1"
Base closure 2: "renamed by same"
Base closure 3: {"a":"Other"}
Base name: "renamed by same"
Base has: [true,false,false]
Base deep: ["Other","none","none"]
Base own: "base own"
Base typed: Base typed: Error Typed static property Base::$typed must not be accessed before initialization
Base here: "renamed by same\/renamed by same"
Base count: 36
Base closure 0: "renamed by same"
Base closure 1: "renamed by same1"
Base closure 2: "renamed by same"
Base closure 3: {"a":"Other"}
Base put: {"k":{"a":"Base"},"n":null}
Base append: "renamed by same+"
Below name: "again+"
Below has: [true,false,false]
Below deep: ["Again","none","none"]
Below own: "base own"
Below typed: "set"
Below here: "again+\/renamed by same+"
Below count: 112
Below closure 0: "again+"
Below closure 1: "again+1"
Below closure 2: "renamed by same+"
Below closure 3: {"a":"Base"}
Below name: "again+"
Below has: [true,false,false]
Below deep: ["Again","none","none"]
Below own: "base own"
Below typed: "set"
Below here: "again+\/renamed by same+"
Below count: 115
Below closure 0: "again+"
Below closure 1: "again+1"
Below closure 2: "renamed by same+"
Below closure 3: {"a":"Base"}
Below name: "again+"
Below has: [true,false,false]
Below deep: ["Again","none","none"]
Below own: "base own"
Below typed: "set"
Below here: "again+\/renamed by same+"
Below count: 118
Below closure 0: "again+"
Below closure 1: "again+1"
Below closure 2: "renamed by same+"
Below closure 3: {"a":"Base"}
Below put: {"k":{"a":"Below"}}
Below append: "again++"
Same name: "renamed by same+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "renamed by same+\/renamed by same+"
Same count: 39
Same closure 0: "renamed by same+"
Same closure 1: "renamed by same+1"
Same closure 2: "renamed by same+"
Same closure 3: {"a":"Base"}
Same name: "renamed by same+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "renamed by same+\/renamed by same+"
Same count: 42
Same closure 0: "renamed by same+"
Same closure 1: "renamed by same+1"
Same closure 2: "renamed by same+"
Same closure 3: {"a":"Base"}
Same name: "renamed by same+"
Same has: [true,false,false]
Same deep: ["Base","none","none"]
Same own: "base own"
Same typed: Same typed: Error Typed static property Base::$typed must not be accessed before initialization
Same here: "renamed by same+\/renamed by same+"
Same count: 45
Same closure 0: "renamed by same+"
Same closure 1: "renamed by same+1"
Same closure 2: "renamed by same+"
Same closure 3: {"a":"Base"}
Same put: {"k":{"a":"Same"},"n":null}
Same append: "renamed by same++"
Hides name: "renamed by same++"
Hides has: [true,false,false]
Hides deep: ["Same","none","none"]
Hides own: Hides own: Error Cannot access private property Hides::$own
Hides typed: Hides typed: Error Typed static property Base::$typed must not be accessed before initialization
Hides here: "renamed by same++\/renamed by same++"
Hides count: 48
Hides closure 0: "renamed by same++"
Hides closure 1: "renamed by same++1"
Hides closure 2: "renamed by same++"
Hides closure 3: {"a":"Same"}
Hides name: "renamed by same++"
Hides has: [true,false,false]
Hides deep: ["Same","none","none"]
Hides own: Hides own: Error Cannot access private property Hides::$own
Hides typed: Hides typed: Error Typed static property Base::$typed must not be accessed before initialization
Hides here: "renamed by same++\/renamed by same++"
Hides count: 51
Hides closure 0: "renamed by same++"
Hides closure 1: "renamed by same++1"
Hides closure 2: "renamed by same++"
Hides closure 3: {"a":"Same"}
Hides name: "renamed by same++"
Hides has: [true,false,false]
Hides deep: ["Same","none","none"]
Hides own: Hides own: Error Cannot access private property Hides::$own
Hides typed: Hides typed: Error Typed static property Base::$typed must not be accessed before initialization
Hides here: "renamed by same++\/renamed by same++"
Hides count: 54
Hides closure 0: "renamed by same++"
Hides closure 1: "renamed by same++1"
Hides closure 2: "renamed by same++"
Hides closure 3: {"a":"Same"}
Hides put: {"k":{"a":"Hides"},"n":null}
Hides append: "renamed by same+++"
Opens name: "renamed by same+++"
Opens has: [true,false,false]
Opens deep: ["Hides","none","none"]
Opens own: "opens own"
Opens typed: Opens typed: Error Typed static property Base::$typed must not be accessed before initialization
Opens here: "renamed by same+++\/renamed by same+++"
Opens count: 57
Opens closure 0: "renamed by same+++"
Opens closure 1: "renamed by same+++1"
Opens closure 2: "renamed by same+++"
Opens closure 3: {"a":"Hides"}
Opens name: "renamed by same+++"
Opens has: [true,false,false]
Opens deep: ["Hides","none","none"]
Opens own: "opens own"
Opens typed: Opens typed: Error Typed static property Base::$typed must not be accessed before initialization
Opens here: "renamed by same+++\/renamed by same+++"
Opens count: 60
Opens closure 0: "renamed by same+++"
Opens closure 1: "renamed by same+++1"
Opens closure 2: "renamed by same+++"
Opens closure 3: {"a":"Hides"}
Opens name: "renamed by same+++"
Opens has: [true,false,false]
Opens deep: ["Hides","none","none"]
Opens own: "opens own"
Opens typed: Opens typed: Error Typed static property Base::$typed must not be accessed before initialization
Opens here: "renamed by same+++\/renamed by same+++"
Opens count: 63
Opens closure 0: "renamed by same+++"
Opens closure 1: "renamed by same+++1"
Opens closure 2: "renamed by same+++"
Opens closure 3: {"a":"Hides"}
Opens put: {"k":{"a":"Opens"},"n":null}
Opens append: "renamed by same++++"
shared: ["renamed by same++++","renamed by same++++","renamed by below","renamed by below"]
-- from traits
First: [1,["First"]]
Second: [2,["First","Second"]]
First: [3,["First","Second","First"]]
Second: [4,["First","Second","First","Second"]]
First: [5,["First","Second","First","Second","First"]]
Second: [6,["First","Second","First","Second","First","Second"]]
Third: [1,["Third"]]
First: 6
Second: 6
Third: 1
Third: [2,["Third","Third"]]
First: 6
Second: 6
Third: 2
Third: [3,["Third","Third","Third"]]
First: 6
Second: 6
Third: 3
-- references and closures of another class
held: ["through a reference","through a reference","renamed by below"]
held: ["through a reference","through a reference","renamed by below"]
held: ["through a reference","through a reference","renamed by below"]
written
bound to Base: ["written","written"]
object of Base: ["written","written"]
bound to Again: ["renamed by below","renamed by below"]
object of Again: ["renamed by below","written"]
bound to Stranger: ["stranger","stranger"]
object of Stranger: ["stranger","written"]
bound to Base: ["written","written"]
object of Base: ["written","written"]
bound to Again: ["renamed by below","renamed by below"]
object of Again: ["renamed by below","written"]
bound to Stranger: ["stranger","stranger"]
object of Stranger: ["stranger","written"]
typed: ["later","later","set"]
Has: "found"
Lone: Lone: Error Access to undeclared static property Lone::$missing
Has: "found"
Lone: Lone: Error Access to undeclared static property Lone::$missing
Has: "found"
Lone: Lone: Error Access to undeclared static property Lone::$missing
fresh: ["fresh","written","written","fresh\/written"]
-- one closure body, called for class after class
own of Base: ["Base","base own"]
own of Hides: ["Hides","hides own"]
own of Opens: ["Opens","opens own"]
own of Same: own of Same: Error Cannot access private property Same::$own
own of Stranger: own of Stranger: Error Access to undeclared static property Stranger::$own
own of Counts: own of Counts: Error Access to undeclared static property Counts::$own
map of Base in Base: {"a":"Opens"}
map of Again in Base: {"a":"Below"}
map of Again in Stranger: "none"
map of Below in Again: {"a":"Below"}
own of Base: ["Base","base own"]
own of Hides: ["Hides","hides own"]
own of Opens: ["Opens","opens own"]
own of Same: own of Same: Error Cannot access private property Same::$own
own of Stranger: own of Stranger: Error Access to undeclared static property Stranger::$own
own of Counts: own of Counts: Error Access to undeclared static property Counts::$own
map of Base in Base: {"a":"Opens"}
map of Again in Base: {"a":"Below"}
map of Again in Stranger: "none"
map of Below in Again: {"a":"Below"}
