<?php
// Method sites on objects of built-in classes, called several times each.
abstract class A { public function __construct(public int $n = 1) {} public function m(string $a, ?A $b = null): ?self { return null; } private function hidden() {} }
class B extends A implements Countable { use T; const X = 1; public function count(): int { return 3; } public function late(Later|Missing|null $x = Undefined::X) {} }
trait T { public function t() {} }
enum E { case One; }
function line(string $label, callable $f): void {
    for ($i = 0; $i < 3; $i++) {
        try { $v = $f($i); echo $label, ' ', is_object($v) ? get_class($v) . (isset($v->name) ? ':' . $v->name : '') : json_encode(is_array($v) ? array_map(fn($x) => is_object($x) ? $x->name : $x, $v) : $v), "\n"; }
        catch (Throwable $e) { echo $label, ' ', get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
    }
}
set_error_handler(function (int $level, string $message, string $file, int $at) { echo "[$level] $message @$at\n"; if (!str_contains($message, 'Passing null')) { ob_start(); debug_print_backtrace(); echo str_replace("'" . substr($file, 0, 15) . "...'", 'FILE', ob_get_clean()); } return true; });
$rc = new ReflectionClass(B::class); $rm = new ReflectionMethod(B::class, 'm'); $rp = $rm->getParameters();
line('constructor', fn() => $rc->getConstructor());
line('parent', fn() => $rc->getParentClass());
line('no parent', function () { $r = new ReflectionClass('A'); return $r->getParentClass(); });
line('parameters', fn() => $rm->getParameters());
line('type', fn($i) => (string) $rp[$i % 2]->getType());
line('traits', fn() => $rc->getTraits());
line('method', fn($i) => $rc->getMethod(['m', 'count', 'T'][$i]));
line('missing method', fn($i) => $rc->getMethod("none$i"));
line('converted', fn($i) => $rc->hasMethod($i));
line('null', fn() => $rc->hasMethod(null));
line('array', fn() => $rc->hasMethod([]));
line('too many', fn() => $rc->getConstructor(1, 2));
line('too few', fn() => $rc->getMethod());
line('undefined', fn() => $rc->hasMethod($nothing));
line('reference', function () use ($rc) { $n = 'm'; $r = &$n; return $rc->hasMethod($n); });
line('named', fn() => $rc->getMethod(name: 'm'));
line('spread', fn() => $rc->getMethod(...['m']));
line('multi-line', fn() => $rc
    ->getMethod('m')
    ->getDeclaringClass()
    ->getMethod(
        'none'
    ));
line('invoke', fn() => $rm->invoke(new B, 'x'));
line('instance', fn() => $rc->newInstance(5));
line('instance args', fn($i) => $rc->newInstanceArgs([$i])->n);
line('constants', fn() => $rc->getConstants());
line('constant', fn() => $rc->getReflectionConstant('X'));
line('interfaces', fn() => $rc->getInterfaceNames());
line('implements', fn($i) => $rc->implementsInterface(['Countable', 'A', 'Nope'][$i]));
line('subclass', fn($i) => $rc->isSubclassOf(['A', 'B', 'Nope'][$i]));
line('default', function () { try { return (new ReflectionParameter(['B', 'late'], 0))->getDefaultValue(); } catch (Error $e) { return $e->getMessage(); } });
line('attributes', fn() => $rc->getAttributes());
line('attributes filter', fn() => $rc->getAttributes('Nope', ReflectionAttribute::IS_INSTANCEOF));
line('closure', fn() => $rm->getClosure(new B)('q'));
echo "== other classes\n";
$q = new SplPriorityQueue; $h = new SplObjectStorage; $f = new SplFixedArray(2); $l = new SplDoublyLinkedList; $ao = new ArrayObject(['b' => 1, 'a' => 2]);
line('queue', function ($i) use ($q) { $q->insert("v$i", $i); return $q->top(); });
line('storage', function ($i) use ($h) { $o = new B($i); $h->attach($o, $i); return $h->contains($o) && $h->offsetExists($o); });
line('fixed', function ($i) use ($f) { $f->offsetSet($i, $i); return $f->offsetGet($i); });
line('list', function ($i) use ($l) { $l->add($i, "x$i"); return $l->offsetGet($i); });
line('list bad', fn($i) => $l->offsetGet(7 + $i));
line('ao', function () use ($ao) { $ao->ksort(); return $ao->getArrayCopy(); });
line('date', fn($i) => (new DateTimeImmutable('2024-01-31 UTC'))->modify(['+1 day', '+1 month', 'nonsense'][$i])->format('Y-m-d'));
line('date sub', fn() => (new DateTime('2024-01-31 UTC'))->sub(new DateInterval('P1D'))->format('c'));
line('interval', fn($i) => (new DateInterval('P1D'))->format('%d'));
line('iterator', function () { $it = new ArrayIterator([1, 2, 3]); $it->next(); $it->seek(2); return $it->current(); });
line('seek', function () { $it = new ArrayIterator([1, 2, 3]); $it->seek(9); });
echo "== autoload from a site\n";
spl_autoload_register(function ($c) { echo "load $c\n"; if ($c === 'Loaded') { eval('class Loaded extends B { const Y = Other::Z; public $p = Other::Z; }'); } if ($c === 'Other') { eval('class Other { const Z = 5; }'); } });
$site = function (string $class) { $r = new ReflectionClass($class); return $r->newInstanceWithoutConstructor()->p; };
var_dump($site('Loaded'), $site('Loaded'));
$r = new ReflectionClass('Loaded'); var_dump($r->getConstants(), $r->getDefaultProperties()['p']);
line('subclass load', fn($i) => $rc->isSubclassOf("Miss$i"));
echo "== overriding and scope\n";
class Mine extends ReflectionClass { public function getName(): string { return 'mine'; } public function getParentClass(): ReflectionClass|false { echo "own\n"; return parent::getParentClass(); } private function secret() {} }
$m = new Mine('B'); $objects = [$rc, $m, $rc, new ReflectionEnum(E::class), $m];
foreach ($objects as $o) { var_dump($o->getName()); $p = $o->getParentClass(); var_dump($p ? $p->name : $p); var_dump($o->getShortName(), $o->hasMethod('secret')); }
echo "== lifetime\n";
class D { function __construct(public $n) {} function __destruct() { echo "~$this->n\n"; } }
$s = new SplObjectStorage;
for ($i = 0; $i < 3; $i++) { $s->attach(new D($i)); $s->removeAll($s); echo "removed $i\n"; }
$x = new SplFixedArray(1);
for ($i = 0; $i < 3; $i++) { $x->offsetSet(0, new D("f$i")); echo "set $i\n"; }
$x->offsetUnset(0); echo "unset\n";
for ($i = 0; $i < 2; $i++) { (new ReflectionClass(new D("t$i")))->getConstructor(); echo "made $i\n"; }
for ($i = 0; $i < 2; $i++) { try { (new ReflectionMethod('D', '__construct'))->invoke(new D("i$i"), "j$i"); } finally { echo "invoked $i\n"; } }
echo "== generators and closures\n";
function gen() { $x = yield 1; echo "got $x\n"; yield 2; }
for ($i = 0; $i < 2; $i++) { $g = gen(); echo $g->current(), $g->send("s$i"), "\n"; $g->next(); var_dump($g->valid()); }
for ($i = 0; $i < 2; $i++) { $c = function ($y) { return $this->n + $y; }; echo $c->call(new B(4), $i), $c->bindTo(new B(7))->__invoke($i), "\n"; }
echo "== exceptions and static methods\n";
function raise($text) { throw new DomainException('m'); }
class Own extends ErrorException { function getTraceAs() { return parent::getTraceAsString(); } }
for ($i = 0; $i < 3; $i++) {
    try { raise("a\\d\n\x01 and more than fifteen"); } catch (DomainException $e) { echo $e->getTraceAsString(), "\n", $e->__toString(), "\n", $e->getMessage(), $e->getLine(), count($e->getTrace()), "\n"; }
    try { throw new Own('own', 3, E_WARNING, 'file', 7, $e); } catch (Own $o) { echo $o->getTraceAsString(), $o->getTraceAs(), $o->getSeverity(), $o->getPrevious()->getMessage(), "\n", $o->__toString(), "\n"; }
    try { intdiv(1, 0); } catch (Error $e) { echo $e->getTraceAsString(), $e->__toString(), "\n"; }
    $date = new DateTimeImmutable('2024-01-01 UTC'); echo $date->createFromFormat('Y-m-d', '2024-02-03')->format('Y-m-d'), get_class($date->createFromMutable(new DateTime('2020-02-02'))), "\n";
    $class = new ReflectionClass('Own'); echo $class->getShortName(), $class->__toString() === '' ? 'empty' : 'text', "\n";
}
