--TEST--
Constructors, member lists, attributes and new instances of the reflection classes
--FILE--
<?php
namespace App;
interface Shape {}
#[\Attribute] final class Mark { public function __construct(public string $name = 'x', public ?int $size = null) {} }
#[\Attribute(\Attribute::TARGET_METHOD | \Attribute::IS_REPEATABLE)] final class OnMethod { public function __construct(public string $name) {} }
#[\Attribute(\Attribute::TARGET_CLASS)] class Table { public array $log = []; public function __construct(public string $name) { $this->log[] = "made $name"; } }
final class NotAttribute {}
#[Table('base')] abstract class Base implements Shape {
    protected int $id = 1; public static int $count = 0; private $hidden;
    public function run(int $a, string ...$rest): ?int { return $a; }
    abstract function later();
}
#[Mark('child', size: 3)] #[Table('children')] #[NotAttribute] #[Missing(1)]
final class Child extends Base {
    public readonly string $title; private ?int $hidden = 2;
    public function __construct(public int $input = 5, string $title = 't') { $this->title = $title; }
    #[OnMethod('a')] #[OnMethod('b')] #[Mark] function later() { return __METHOD__; }
    #[Mark] #[Mark] private function twice() {}
    function __invoke() { return 'invoked'; }
}
class Plain { public $dyn; public function __construct(public int $a, protected ?string $b = null) {} }
class MyClass extends \ReflectionClass { public $extra = 7; }
class MyMethod extends \ReflectionMethod { public $extra = 8; function __construct($c, $m) { parent::__construct($c, $m); } }
class MyProperty extends \ReflectionProperty { public string $first = 'f'; }
function show($v) {
    if (is_array($v)) return '[' . implode(', ', array_map(fn($k, $x) => "$k: " . show($x), array_keys($v), $v)) . ']';
    return is_object($v) ? get_class($v) . ' ' . show(get_object_vars($v)) : var_export($v, true);
}
function attempt(callable $f) {
    try { echo show($f()), "\n"; }
    catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n", preg_replace('~/\S*/~', '', $e->getTraceAsString()), "\n"; }
}
for ($round = 0; $round < 2; $round++) {
    echo "== round $round\n";
    $child = new Child($round);
    foreach ([Child::class, 'app\child', '\App\Child', $child, 'App\Nope', '', 5, 1.5] as $target) attempt(fn() => new \ReflectionClass($target));
    attempt(fn() => new \ReflectionClass(null)); attempt(fn() => new \ReflectionClass([])); attempt(fn() => new \ReflectionClass()); attempt(fn() => new \ReflectionClass(1, 2));
    attempt(fn() => new \ReflectionObject($child)); attempt(fn() => new \ReflectionObject('App\Child'));
    attempt(fn() => new MyClass(Child::class)); attempt(fn() => new MyMethod(Child::class, 'RUN')); attempt(fn() => new MyProperty($child, 'hidden'));
    foreach ([[Child::class, 'run'], [$child, 'RUN'], ['app\child', '__construct'], [Child::class, 'twice'], [Child::class, 'nope'], ['Nope', 'x'], [$child, '__invoke'], [Child::class, 5]] as [$c, $m])
        attempt(fn() => new \ReflectionMethod($c, $m));
    attempt(fn() => new \ReflectionMethod('App\Child::run')); attempt(fn() => new \ReflectionMethod($child, null)); attempt(fn() => new \ReflectionMethod(fn() => 1, '__invoke'));
    attempt(fn() => new \ReflectionMethod(objectOrMethod: Child::class, method: 'run'));
    foreach ([[Child::class, 'id'], [$child, 'title'], [Child::class, 'hidden'], [Base::class, 'hidden'], [Child::class, 'count'], [Child::class, 'Title'], [Child::class, 'nope'], ['Nope', 'x']] as [$c, $m])
        attempt(fn() => new \ReflectionProperty($c, $m));
    $plain = new Plain(1); @$plain->made = 3; attempt(fn() => new \ReflectionProperty($plain, 'made')); attempt(fn() => (new \ReflectionProperty($plain, 'made'))->getValue($plain));
    attempt(fn() => new \ReflectionFunction('App\attempt')); attempt(fn() => new \ReflectionFunction('strlen')); attempt(fn() => new \ReflectionFunction('nope'));
    $c = new \ReflectionClass(Child::class);
    foreach ([[], [null], [\ReflectionProperty::IS_PUBLIC], [\ReflectionProperty::IS_PRIVATE | \ReflectionProperty::IS_STATIC], [0], [-1], ['1'], ['x'], [1, 2]] as $args) attempt(fn() => array_map(fn($p) => "$p->class::$p->name", $c->getProperties(...$args)));
    attempt(fn() => array_map(fn($p) => "$p->class::$p->name", $c->getProperties())); attempt(fn() => array_map(fn($p) => $p->name, $c->getProperties(1)));
    attempt(fn() => array_map(fn($p) => $p->name, (new \ReflectionObject($plain))->getProperties())); attempt(fn() => array_map(fn($p) => $p->name, (new \ReflectionObject($plain))->getProperties(2)));
    attempt(fn() => $c->getAttributes()); attempt(fn() => $c->getAttributes(null)); attempt(fn() => $c->getAttributes(Mark::class)); attempt(fn() => $c->getAttributes('app\MARK', 0)); attempt(fn() => $c->getAttributes('Nope'));
    attempt(fn() => $c->getAttributes('Nope', 2)); attempt(fn() => $c->getAttributes(Mark::class, 2)); attempt(fn() => $c->getAttributes(Mark::class, 1)); attempt(fn() => $c->getAttributes(null, 2));
    attempt(fn() => (new \ReflectionClass('stdClass'))->getAttributes()); attempt(fn() => (new \ReflectionClass(Mark::class))->getAttributes()[0]->getArguments());
    foreach ($c->getAttributes() as $a) attempt(fn() => $a->newInstance());
    foreach (['later', 'twice', 'run'] as $m) { $r = new \ReflectionMethod(Child::class, $m); attempt(fn() => $r->getAttributes()); attempt(fn() => $r->getAttributes(Mark::class)); foreach ($r->getAttributes() as $a) attempt(fn() => $a->newInstance()); }
    $p = new \ReflectionClass(Plain::class);
    foreach ([[1], [1, 'b'], ['a' => 2, 'b' => 'z'], ['b' => 'z', 'a' => 3], ['x'], [], ['c' => 1], [1, 'b', 3], ['5']] as $args) attempt(fn() => $p->newInstanceArgs($args));
    attempt(fn() => $p->newInstanceArgs()); attempt(fn() => (new \ReflectionClass(Base::class))->newInstanceArgs([])); attempt(fn() => (new \ReflectionClass(Shape::class))->newInstanceArgs()); attempt(fn() => (new \ReflectionClass('stdClass'))->newInstanceArgs());
    attempt(fn() => (new \ReflectionClass(NotAttribute::class))->newInstanceArgs([1]));
    attempt(function () { $r = new \ReflectionClass(Child::class); $r->__construct(Plain::class); return $r->getName() . $r->name; });
    attempt(function () { $r = new \ReflectionMethod(Child::class, 'run'); $r->__construct(Child::class, 'later'); return "$r->class $r->name"; });
    attempt(fn() => new \ArrayObject([1, 2])); attempt(fn() => new \ArrayIterator('x')); attempt(fn() => (string) (new \DateTimeZone('Europe/Amsterdam'))->getName()); attempt(fn() => new \DateTimeZone('Nope/Zone'));
}
--EXPECTF--
== round 0
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionException: Class "App\Nope" does not exist @36
#0 %s(36): ReflectionClass->__construct('App\\Nope')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "" does not exist @36
#0 %s(36): ReflectionClass->__construct('')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "5" does not exist @36
#0 %s(36): ReflectionClass->__construct('5')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "1.5" does not exist @36
#0 %s(36): ReflectionClass->__construct('1.5')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}

Deprecated: ReflectionClass::__construct(): Passing null to parameter #1 ($objectOrClass) of type object|string is deprecated in %s on line 37
ReflectionException: Class "" does not exist @37
#0 %s(37): ReflectionClass->__construct('')
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
TypeError: ReflectionClass::__construct(): Argument #1 ($objectOrClass) must be of type object|string, array given @37
#0 %s(37): ReflectionClass->__construct(Array)
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::__construct() expects exactly 1 argument, 0 given @37
#0 %s(37): ReflectionClass->__construct()
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::__construct() expects exactly 1 argument, 2 given @37
#0 %s(37): ReflectionClass->__construct(1, 2)
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ReflectionObject [name: 'App\\Child']
TypeError: ReflectionObject::__construct(): Argument #1 ($object) must be of type object, string given @38
#0 %s(38): ReflectionObject->__construct('App\\Child')
#1 %s(30): {closure:%s:38}()
#2 %s(38): App\attempt(Object(Closure))
#3 {main}
App\MyClass [name: 'App\\Child', extra: 7]
App\MyMethod [name: 'run', class: 'App\\Base', extra: 8]
App\MyProperty [name: 'hidden', class: 'App\\Child', first: 'f']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionMethod [name: '__construct', class: 'App\\Child']
ReflectionMethod [name: 'twice', class: 'App\\Child']
ReflectionException: Method App\Child::nope() does not exist @41
#0 %s(41): ReflectionMethod->__construct('App\\Child', 'nope')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "Nope" does not exist @41
#0 %s(41): ReflectionMethod->__construct('Nope', 'x')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}
ReflectionMethod [name: '__invoke', class: 'App\\Child']
ReflectionException: Method App\Child::5() does not exist @41
#0 %s(41): ReflectionMethod->__construct('App\\Child', '5')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}

Deprecated: Calling ReflectionMethod::__construct() with 1 argument is deprecated, use ReflectionMethod::createFromMethodName() instead in %s on line 42
ReflectionMethod [name: 'run', class: 'App\\Base']
ValueError: ReflectionMethod::__construct(): Argument #2 ($method) cannot be null when argument #1 ($objectOrMethod) is an object @42
#0 %s(42): ReflectionMethod->__construct(Object(App\Child), NULL)
#1 %s(30): {closure:%s:42}()
#2 %s(42): App\attempt(Object(Closure))
#3 {main}
ReflectionMethod [name: '__invoke', class: 'Closure']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionProperty [name: 'id', class: 'App\\Base']
ReflectionProperty [name: 'title', class: 'App\\Child']
ReflectionProperty [name: 'hidden', class: 'App\\Child']
ReflectionProperty [name: 'hidden', class: 'App\\Base']
ReflectionProperty [name: 'count', class: 'App\\Base']
ReflectionException: Property App\Child::$Title does not exist @45
#0 %s(45): ReflectionProperty->__construct('App\\Child', 'Title')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Property App\Child::$nope does not exist @45
#0 %s(45): ReflectionProperty->__construct('App\\Child', 'nope')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "Nope" does not exist @45
#0 %s(45): ReflectionProperty->__construct('Nope', 'x')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionProperty [name: 'made', class: 'App\\Plain']
3
ReflectionFunction [name: 'App\\attempt']
ReflectionFunction [name: 'strlen']
ReflectionException: Function nope() does not exist @47
#0 %s(47): ReflectionFunction->__construct('nope')
#1 %s(30): {closure:%s:47}()
#2 %s(47): App\attempt(Object(Closure))
#3 {main}
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::input', 2: 'App\\Base::count']
[0: 'App\\Child::hidden', 1: 'App\\Base::count']
[]
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::input', 2: 'App\\Base::count']
TypeError: ReflectionClass::getProperties(): Argument #1 ($filter) must be of type ?int, string given @49
#0 %s(49): ReflectionClass->getProperties('x')
#1 %s(30): {closure:%s:49}()
#2 %s(49): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::getProperties() expects at most 1 argument, 2 given @49
#0 %s(49): ReflectionClass->getProperties(1, 2)
#1 %s(30): {closure:%s:49}()
#2 %s(49): App\attempt(Object(Closure))
#3 {main}
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'title', 1: 'input', 2: 'count']
[0: 'dyn', 1: 'a', 2: 'b', 3: 'made']
[0: 'b']
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark']]
[]
Error: Class "Nope" not found @53
#0 %s(53): ReflectionClass->getAttributes('Nope', 2)
#1 %s(30): {closure:%s:53}()
#2 %s(53): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\Mark']]
ValueError: ReflectionClass::getAttributes(): Argument #2 ($flags) must be a valid attribute filter flag @53
#0 %s(53): ReflectionClass->getAttributes('App\\Mark', 1)
#1 %s(30): {closure:%s:53}()
#2 %s(53): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'AllowDynamicProperties']]
[]
App\Mark [name: 'child', size: 3]
App\Table [log: [0: 'made children'], name: 'children']
Error: Attempting to use non-attribute class "App\NotAttribute" as attribute @55
#0 %s(55): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:55}()
#2 %s(55): App\attempt(Object(Closure))
#3 {main}
Error: Attribute class "App\Missing" not found @55
#0 %s(55): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:55}()
#2 %s(55): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\OnMethod'], 1: ReflectionAttribute [name: 'App\\OnMethod'], 2: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark']]
App\OnMethod [name: 'a']
App\OnMethod [name: 'b']
App\Mark [name: 'x', size: NULL]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Mark']]
Error: Attribute "App\Mark" must not be repeated @56
#0 %s(56): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:56}()
#2 %s(56): App\attempt(Object(Closure))
#3 {main}
Error: Attribute "App\Mark" must not be repeated @56
#0 %s(56): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:56}()
#2 %s(56): App\attempt(Object(Closure))
#3 {main}
[]
[]
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 2]
App\Plain [dyn: NULL, a: 3]
TypeError: App\Plain::__construct(): Argument #1 ($a) must be of type int, string given @21
#0 [internal function]: App\Plain->__construct('x')
#1 %s(58): ReflectionClass->newInstanceArgs(Array)
#2 %s(30): {closure:%s:58}()
#3 %s(58): App\attempt(Object(Closure))
#4 {main}
ArgumentCountError: Too few arguments to function App\Plain::__construct(), 0 passed and at least 1 expected @21
#0 [internal function]: App\Plain->__construct()
#1 %s(58): ReflectionClass->newInstanceArgs(Array)
#2 %s(30): {closure:%s:58}()
#3 %s(58): App\attempt(Object(Closure))
#4 {main}
Error: Unknown named parameter $c @58
#0 %s(58): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:58}()
#2 %s(58): App\attempt(Object(Closure))
#3 {main}
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 5]
ArgumentCountError: Too few arguments to function App\Plain::__construct(), 0 passed and at least 1 expected @21
#0 [internal function]: App\Plain->__construct()
#1 %s(59): ReflectionClass->newInstanceArgs()
#2 %s(30): {closure:%s:59}()
#3 %s(59): App\attempt(Object(Closure))
#4 {main}
Error: Cannot instantiate abstract class App\Base @59
#0 %s(59): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:59}()
#2 %s(59): App\attempt(Object(Closure))
#3 {main}
Error: Cannot instantiate interface App\Shape @59
#0 %s(59): ReflectionClass->newInstanceArgs()
#1 %s(30): {closure:%s:59}()
#2 %s(59): App\attempt(Object(Closure))
#3 {main}
stdClass []
ReflectionException: Class App\NotAttribute does not have a constructor, so you cannot pass any constructor arguments @60
#0 %s(60): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:60}()
#2 %s(60): App\attempt(Object(Closure))
#3 {main}
'App\\PlainApp\\Plain'
'App\\Child later'
ArrayObject []
TypeError: ArrayIterator::__construct(): Argument #1 ($array) must be of type array, string given @63
#0 %s(63): ArrayIterator->__construct('x')
#1 %s(30): {closure:%s:63}()
#2 %s(63): App\attempt(Object(Closure))
#3 {main}
'Europe/Amsterdam'
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @63
#0 %s(63): DateTimeZone->__construct('Nope/Zone')
#1 %s(30): {closure:%s:63}()
#2 %s(63): App\attempt(Object(Closure))
#3 {main}
== round 1
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionClass [name: 'App\\Child']
ReflectionException: Class "App\Nope" does not exist @36
#0 %s(36): ReflectionClass->__construct('App\\Nope')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "" does not exist @36
#0 %s(36): ReflectionClass->__construct('')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "5" does not exist @36
#0 %s(36): ReflectionClass->__construct('5')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "1.5" does not exist @36
#0 %s(36): ReflectionClass->__construct('1.5')
#1 %s(30): {closure:%s:36}()
#2 %s(36): App\attempt(Object(Closure))
#3 {main}

Deprecated: ReflectionClass::__construct(): Passing null to parameter #1 ($objectOrClass) of type object|string is deprecated in %s on line 37
ReflectionException: Class "" does not exist @37
#0 %s(37): ReflectionClass->__construct('')
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
TypeError: ReflectionClass::__construct(): Argument #1 ($objectOrClass) must be of type object|string, array given @37
#0 %s(37): ReflectionClass->__construct(Array)
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::__construct() expects exactly 1 argument, 0 given @37
#0 %s(37): ReflectionClass->__construct()
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::__construct() expects exactly 1 argument, 2 given @37
#0 %s(37): ReflectionClass->__construct(1, 2)
#1 %s(30): {closure:%s:37}()
#2 %s(37): App\attempt(Object(Closure))
#3 {main}
ReflectionObject [name: 'App\\Child']
TypeError: ReflectionObject::__construct(): Argument #1 ($object) must be of type object, string given @38
#0 %s(38): ReflectionObject->__construct('App\\Child')
#1 %s(30): {closure:%s:38}()
#2 %s(38): App\attempt(Object(Closure))
#3 {main}
App\MyClass [name: 'App\\Child', extra: 7]
App\MyMethod [name: 'run', class: 'App\\Base', extra: 8]
App\MyProperty [name: 'hidden', class: 'App\\Child', first: 'f']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionMethod [name: '__construct', class: 'App\\Child']
ReflectionMethod [name: 'twice', class: 'App\\Child']
ReflectionException: Method App\Child::nope() does not exist @41
#0 %s(41): ReflectionMethod->__construct('App\\Child', 'nope')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "Nope" does not exist @41
#0 %s(41): ReflectionMethod->__construct('Nope', 'x')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}
ReflectionMethod [name: '__invoke', class: 'App\\Child']
ReflectionException: Method App\Child::5() does not exist @41
#0 %s(41): ReflectionMethod->__construct('App\\Child', '5')
#1 %s(30): {closure:%s:41}()
#2 %s(41): App\attempt(Object(Closure))
#3 {main}

Deprecated: Calling ReflectionMethod::__construct() with 1 argument is deprecated, use ReflectionMethod::createFromMethodName() instead in %s on line 42
ReflectionMethod [name: 'run', class: 'App\\Base']
ValueError: ReflectionMethod::__construct(): Argument #2 ($method) cannot be null when argument #1 ($objectOrMethod) is an object @42
#0 %s(42): ReflectionMethod->__construct(Object(App\Child), NULL)
#1 %s(30): {closure:%s:42}()
#2 %s(42): App\attempt(Object(Closure))
#3 {main}
ReflectionMethod [name: '__invoke', class: 'Closure']
ReflectionMethod [name: 'run', class: 'App\\Base']
ReflectionProperty [name: 'id', class: 'App\\Base']
ReflectionProperty [name: 'title', class: 'App\\Child']
ReflectionProperty [name: 'hidden', class: 'App\\Child']
ReflectionProperty [name: 'hidden', class: 'App\\Base']
ReflectionProperty [name: 'count', class: 'App\\Base']
ReflectionException: Property App\Child::$Title does not exist @45
#0 %s(45): ReflectionProperty->__construct('App\\Child', 'Title')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Property App\Child::$nope does not exist @45
#0 %s(45): ReflectionProperty->__construct('App\\Child', 'nope')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionException: Class "Nope" does not exist @45
#0 %s(45): ReflectionProperty->__construct('Nope', 'x')
#1 %s(30): {closure:%s:45}()
#2 %s(45): App\attempt(Object(Closure))
#3 {main}
ReflectionProperty [name: 'made', class: 'App\\Plain']
3
ReflectionFunction [name: 'App\\attempt']
ReflectionFunction [name: 'strlen']
ReflectionException: Function nope() does not exist @47
#0 %s(47): ReflectionFunction->__construct('nope')
#1 %s(30): {closure:%s:47}()
#2 %s(47): App\attempt(Object(Closure))
#3 {main}
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::input', 2: 'App\\Base::count']
[0: 'App\\Child::hidden', 1: 'App\\Base::count']
[]
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'App\\Child::title', 1: 'App\\Child::input', 2: 'App\\Base::count']
TypeError: ReflectionClass::getProperties(): Argument #1 ($filter) must be of type ?int, string given @49
#0 %s(49): ReflectionClass->getProperties('x')
#1 %s(30): {closure:%s:49}()
#2 %s(49): App\attempt(Object(Closure))
#3 {main}
ArgumentCountError: ReflectionClass::getProperties() expects at most 1 argument, 2 given @49
#0 %s(49): ReflectionClass->getProperties(1, 2)
#1 %s(30): {closure:%s:49}()
#2 %s(49): App\attempt(Object(Closure))
#3 {main}
[0: 'App\\Child::title', 1: 'App\\Child::hidden', 2: 'App\\Child::input', 3: 'App\\Base::id', 4: 'App\\Base::count']
[0: 'title', 1: 'input', 2: 'count']
[0: 'dyn', 1: 'a', 2: 'b', 3: 'made']
[0: 'b']
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark']]
[]
Error: Class "Nope" not found @53
#0 %s(53): ReflectionClass->getAttributes('Nope', 2)
#1 %s(30): {closure:%s:53}()
#2 %s(53): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\Mark']]
ValueError: ReflectionClass::getAttributes(): Argument #2 ($flags) must be a valid attribute filter flag @53
#0 %s(53): ReflectionClass->getAttributes('App\\Mark', 1)
#1 %s(30): {closure:%s:53}()
#2 %s(53): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Table'], 2: ReflectionAttribute [name: 'App\\NotAttribute'], 3: ReflectionAttribute [name: 'App\\Missing']]
[0: ReflectionAttribute [name: 'AllowDynamicProperties']]
[]
App\Mark [name: 'child', size: 3]
App\Table [log: [0: 'made children'], name: 'children']
Error: Attempting to use non-attribute class "App\NotAttribute" as attribute @55
#0 %s(55): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:55}()
#2 %s(55): App\attempt(Object(Closure))
#3 {main}
Error: Attribute class "App\Missing" not found @55
#0 %s(55): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:55}()
#2 %s(55): App\attempt(Object(Closure))
#3 {main}
[0: ReflectionAttribute [name: 'App\\OnMethod'], 1: ReflectionAttribute [name: 'App\\OnMethod'], 2: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark']]
App\OnMethod [name: 'a']
App\OnMethod [name: 'b']
App\Mark [name: 'x', size: NULL]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Mark']]
[0: ReflectionAttribute [name: 'App\\Mark'], 1: ReflectionAttribute [name: 'App\\Mark']]
Error: Attribute "App\Mark" must not be repeated @56
#0 %s(56): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:56}()
#2 %s(56): App\attempt(Object(Closure))
#3 {main}
Error: Attribute "App\Mark" must not be repeated @56
#0 %s(56): ReflectionAttribute->newInstance()
#1 %s(30): {closure:%s:56}()
#2 %s(56): App\attempt(Object(Closure))
#3 {main}
[]
[]
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 2]
App\Plain [dyn: NULL, a: 3]
TypeError: App\Plain::__construct(): Argument #1 ($a) must be of type int, string given @21
#0 [internal function]: App\Plain->__construct('x')
#1 %s(58): ReflectionClass->newInstanceArgs(Array)
#2 %s(30): {closure:%s:58}()
#3 %s(58): App\attempt(Object(Closure))
#4 {main}
ArgumentCountError: Too few arguments to function App\Plain::__construct(), 0 passed and at least 1 expected @21
#0 [internal function]: App\Plain->__construct()
#1 %s(58): ReflectionClass->newInstanceArgs(Array)
#2 %s(30): {closure:%s:58}()
#3 %s(58): App\attempt(Object(Closure))
#4 {main}
Error: Unknown named parameter $c @58
#0 %s(58): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:58}()
#2 %s(58): App\attempt(Object(Closure))
#3 {main}
App\Plain [dyn: NULL, a: 1]
App\Plain [dyn: NULL, a: 5]
ArgumentCountError: Too few arguments to function App\Plain::__construct(), 0 passed and at least 1 expected @21
#0 [internal function]: App\Plain->__construct()
#1 %s(59): ReflectionClass->newInstanceArgs()
#2 %s(30): {closure:%s:59}()
#3 %s(59): App\attempt(Object(Closure))
#4 {main}
Error: Cannot instantiate abstract class App\Base @59
#0 %s(59): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:59}()
#2 %s(59): App\attempt(Object(Closure))
#3 {main}
Error: Cannot instantiate interface App\Shape @59
#0 %s(59): ReflectionClass->newInstanceArgs()
#1 %s(30): {closure:%s:59}()
#2 %s(59): App\attempt(Object(Closure))
#3 {main}
stdClass []
ReflectionException: Class App\NotAttribute does not have a constructor, so you cannot pass any constructor arguments @60
#0 %s(60): ReflectionClass->newInstanceArgs(Array)
#1 %s(30): {closure:%s:60}()
#2 %s(60): App\attempt(Object(Closure))
#3 {main}
'App\\PlainApp\\Plain'
'App\\Child later'
ArrayObject []
TypeError: ArrayIterator::__construct(): Argument #1 ($array) must be of type array, string given @63
#0 %s(63): ArrayIterator->__construct('x')
#1 %s(30): {closure:%s:63}()
#2 %s(63): App\attempt(Object(Closure))
#3 {main}
'Europe/Amsterdam'
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @63
#0 %s(63): DateTimeZone->__construct('Nope/Zone')
#1 %s(30): {closure:%s:63}()
#2 %s(63): App\attempt(Object(Closure))
#3 {main}
