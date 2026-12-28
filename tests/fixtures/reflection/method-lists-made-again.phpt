--TEST--
getMethods() returns the same methods with new objects each time a class is asked
--FILE--
<?php
#[Attribute] class Tag { function __construct(public $v = null) {} }
abstract class Base {
    public function __construct(protected int $n = 1) {}
    abstract public function area(): float;
    final protected static function make(): static { return new static; }
    private function hidden(?int $a, int|string $b = 2): ?string { return null; }
}
class Child extends Base {
    #[Tag(1)] public function area(int ...$x): float { return 1.5; }
    public function both(): Countable&Iterator { }
    public function either(): int|null|string { return 1; }
}
interface None {}
function show(array $list) {
    foreach ($list as $key => $m) {
        $t = $m->getReturnType();
        echo $key, ' ', $m::class, ' ', $m->class, '::', $m->name, ' ', $m->getModifiers(), ' ',
            $t === null ? '-' : $t::class . ' ' . $t . ' ' . var_export($t->allowsNull(), true), "\n";
    }
}
$class = new ReflectionClass('Child');
show($class->getMethods());                       // first
echo "--\n";
show($class->getMethods());                       // again
echo "-- static\n";
show($class->getMethods(ReflectionMethod::IS_STATIC));
show($class->getMethods(filter: ReflectionMethod::IS_FINAL | ReflectionMethod::IS_PRIVATE));
var_dump($class->getMethods(0), (new ReflectionClass('None'))->getMethods(), (new ReflectionClass('None'))->getMethods());
echo "-- null\n";
var_dump(count($class->getMethods(null)));
echo "-- new objects each time\n";
$a = $class->getMethods(); $b = $class->getMethods();
var_dump($a[0] === $b[0], $a[0] == $b[0], spl_object_id($a[1]) - spl_object_id($a[0]), spl_object_id($b[0]) - spl_object_id($a[0]) === count($a));
$x = $a[0]->getReturnType(); $y = $a[0]->getReturnType();
var_dump($x === $y, $x == $y, $x->getName(), $y->isBuiltin());
echo "-- a union's parts\n";
$either = $class->getMethod('either')->getReturnType();
foreach ([1, 2] as $_) foreach ($either->getTypes() as $part) echo $part::class, ' ', $part->getName(), ' ', var_export($part->allowsNull(), true), "\n";
echo "-- wrong filters\n";
foreach (['x', [], '16'] as $filter) {
    try { echo count($class->getMethods($filter)), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
try { $class->getMethods(1, 2); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
echo "-- a class of its own\n";
class Mine extends ReflectionClass { public function getMethods(?int $filter = null): array { return array_slice(parent::getMethods($filter), 0, 1); } }
show((new Mine('Child'))->getMethods());
show((new Mine('Child'))->getMethods());
echo "-- an object\n";
show((new ReflectionObject(new Child))->getMethods(ReflectionMethod::IS_PUBLIC));
--EXPECT--
0 ReflectionMethod Child::area 1 ReflectionNamedType float false
1 ReflectionMethod Child::both 1 ReflectionIntersectionType Countable&Iterator false
2 ReflectionMethod Child::either 1 ReflectionUnionType string|int|null true
3 ReflectionMethod Base::__construct 1 -
4 ReflectionMethod Base::make 50 ReflectionNamedType static false
--
0 ReflectionMethod Child::area 1 ReflectionNamedType float false
1 ReflectionMethod Child::both 1 ReflectionIntersectionType Countable&Iterator false
2 ReflectionMethod Child::either 1 ReflectionUnionType string|int|null true
3 ReflectionMethod Base::__construct 1 -
4 ReflectionMethod Base::make 50 ReflectionNamedType static false
-- static
0 ReflectionMethod Base::make 50 ReflectionNamedType static false
0 ReflectionMethod Base::make 50 ReflectionNamedType static false
array(0) {
}
array(0) {
}
array(0) {
}
-- null
int(5)
-- new objects each time
bool(false)
bool(true)
int(-1)
bool(false)
bool(false)
bool(true)
string(5) "float"
bool(true)
-- a union's parts
ReflectionNamedType string false
ReflectionNamedType int false
ReflectionNamedType null true
ReflectionNamedType string false
ReflectionNamedType int false
ReflectionNamedType null true
-- wrong filters
ReflectionClass::getMethods(): Argument #1 ($filter) must be of type ?int, string given
ReflectionClass::getMethods(): Argument #1 ($filter) must be of type ?int, array given
1
ReflectionClass::getMethods() expects at most 1 argument, 2 given
-- a class of its own
0 ReflectionMethod Child::area 1 ReflectionNamedType float false
0 ReflectionMethod Child::area 1 ReflectionNamedType float false
-- an object
0 ReflectionMethod Child::area 1 ReflectionNamedType float false
1 ReflectionMethod Child::both 1 ReflectionIntersectionType Countable&Iterator false
2 ReflectionMethod Child::either 1 ReflectionUnionType string|int|null true
3 ReflectionMethod Base::__construct 1 -
