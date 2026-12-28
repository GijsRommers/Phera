--TEST--
Reflectors of closures of one declaration show their own scope, object and captures
--FILE--
<?php
class A {
    const K = 'a';
    public function __construct(public string $n = 'x') {}
    public function make($cap = 5) { $other = [1]; return function (int $p = self::K . 1, ?A $q = null) use ($cap, &$other): ?string { static $s = 3; return null; }; }
    public static function still() { return static fn (string $p = self::K) => $p; }
}
class B extends A { const K = 'b'; }
class C { const K = 'c'; }
function show(Closure $c) {
    $r = new ReflectionFunction($c);
    echo $r->getName() === (new ReflectionFunction($c))->getName() ? 'same name' : 'other name', ' ',
        $r->getClosureScopeClass()?->name ?? '-', ' ', $r->getClosureCalledClass()?->name ?? '-', ' ',
        $r->getClosureThis() === null ? '-' : $r->getClosureThis()::class . ' ' . ($r->getClosureThis()->n ?? '?'), ' ',
        var_export($r->isStatic(), true), ' ', $r->getReturnType() ?? 'none', "\n";
    foreach ($r->getParameters() as $p) {
        echo '  ', $p->name, ' ', $p->getType(), ' ';
        try { var_dump($p->getDefaultValue()); } catch (Throwable $e) { echo $e::class, ' ', $e->getMessage(), "\n"; }
    }
    echo '  ', json_encode($r->getClosureUsedVariables()), ' ', json_encode($r->getStaticVariables()), "\n";
}
$a = (new A('one'))->make(); $b = (new B('two'))->make(['k' => 1]);
foreach ([1, 2] as $_) { show($a); show($b); }
echo "-- other scopes of the same declaration\n";
show(Closure::bind($a, new C, C::class));
show($a);
show(Closure::bind($a, null, null));
show(Closure::bind($a, new B('three')));
show(A::still()); show(B::still()); show(Closure::bind(A::still(), null, B::class));
echo "-- captures\n";
$v = 1; $o = new C;
$by = function () use (&$v, $o) {};
$used = (new ReflectionFunction($by))->getClosureUsedVariables();
$v = 2;
var_dump($used);
$used['v'] = 3; var_dump($v);
var_dump((new ReflectionFunction(function () {}))->getClosureUsedVariables());
$missing = @(fn () => $undefined);
var_dump((new ReflectionFunction($missing))->getClosureUsedVariables());
echo "-- the closure lives as long as its reflector\n";
class D { function __destruct() { echo "destroyed\n"; } }
$d = new D; $f = function () use ($d) {}; unset($d);
$r = new ReflectionFunction($f); unset($f);
echo "kept\n"; unset($r); echo "after\n";
echo "-- through call syntax and names\n";
show((new A('four'))->make(...));
var_dump((new ReflectionFunction('strtolower'))->isClosure(), (new ReflectionFunction($a))->isClosure());
var_dump((new ReflectionMethod($a, '__invoke'))->getClosureScopeClass()?->name, (string) (new ReflectionMethod($a, '__invoke'))->getReturnType());
echo "-- subclass\n";
class Fn2 extends ReflectionFunction { public $extra = 1; function __construct($c) { parent::__construct($c); } }
foreach ([$a, $b] as $c) { $r = new Fn2($c); echo $r->getClosureCalledClass()->name, count($r->getClosureUsedVariables()), "\n"; }
var_dump($r);
--EXPECT--
same name A A A one false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name A B B two false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":{"k":1},"other":[1]} {"cap":{"k":1},"other":[1],"s":3}
same name A A A one false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name A B B two false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":{"k":1},"other":[1]} {"cap":{"k":1},"other":[1],"s":3}
-- other scopes of the same declaration
same name C C C ? false ?string
  p int string(2) "c1"
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name A A A one false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name - - - false ?string
  p int Error Cannot access "self" when no class scope is active
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name A B B three false ?string
  p int string(2) "a1"
  q ?A NULL
  {"cap":5,"other":[1]} {"cap":5,"other":[1],"s":3}
same name A A - true none
  p string string(1) "a"
  [] []
same name A B - true none
  p string string(1) "a"
  [] []
same name B B - true none
  p string string(1) "b"
  [] []
-- captures
array(2) {
  ["v"]=>
  &int(2)
  ["o"]=>
  object(C)#5 (0) {
  }
}
int(3)
array(0) {
}
array(0) {
}
-- the closure lives as long as its reflector
kept
destroyed
after
-- through call syntax and names
same name A A A four false none
  cap  int(5)
  [] []
bool(false)
bool(true)
NULL
string(7) "?string"
-- subclass
A2
B2
object(Fn2)#11 (2) {
  ["name"]=>
  string(21) "{closure:A::make():5}"
  ["extra"]=>
  int(1)
}
