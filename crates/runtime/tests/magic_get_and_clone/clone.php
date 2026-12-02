<?php
// `clone $object` copied by the interpreter loop, with and without `__clone`.
// Every case runs at counts 1, 3 and 300 so that it is seen cold and hot.
error_reporting(E_ALL);
ini_set('display_errors', '1');

function t(string $name, callable $f): void
{
    foreach ([1, 3, 300] as $n) {
        ob_start();
        try {
            $r = $f($n);
        } catch (\Throwable $e) {
            $r = get_class($e) . ':' . $e->getMessage() . '@' . $e->getLine();
        }
        $o = str_replace(__DIR__, '%DIR%', ob_get_clean());
        $shown = str_replace(__DIR__, '%DIR%', json_encode($r));
        echo "$name n=$n r=$shown out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}

function copy_of($x) { $y = clone $x; return $y; }

class Plain { public $a = 1; public $arr = [1, 2]; public $obj; protected $p = 'p'; private $q = 'q'; public function inner() { return [$this->p, $this->q]; } }
t('plain', function ($n) {
    $p = new Plain; $p->obj = new stdClass; $p->obj->v = 1;
    for ($i = 0; $i < $n; $i++) { $c = copy_of($p); }
    $c->a = 2; $c->arr[] = 3; $c->obj->v = 2;
    return [$p->a, $p->arr, $c->a, $c->arr, $p->obj->v, $c->inner(), spl_object_id($c) !== spl_object_id($p), get_class($c)];
});
class Counted { public $n = 0; public $id; public function __clone(): void { $this->n++; $this->id = spl_object_id($this); echo "__clone\n"; } }
t('with-clone', function ($n) {
    $w = new Counted;
    for ($i = 0; $i < $n; $i++) { $w = copy_of($w); }
    return [$w->n, $w->id === spl_object_id($w)];
});
t('discarded', function ($n) { $w = new Counted; for ($i = 0; $i < $n; $i++) { clone $w; } return $w->n; });
class Stamped extends DateTimeImmutable { public ?int $cid = null; public bool $fresh = true; public function __clone(): void { $this->cid = spl_object_id($this); $this->fresh = false; } }
t('date-subclass', function ($n) {
    $d = new Stamped('2024-01-02 03:04:05', new DateTimeZone('UTC'));
    for ($i = 0; $i < $n; $i++) { $e = copy_of($d); }
    $f = $e->modify('+1 day');
    return [$e->format('c'), $f->format('c'), $e->cid === spl_object_id($e), $e->fresh, $d->fresh, $e == $d, get_class($f)];
});
t('date', function ($n) {
    $dt = new DateTime('2020-05-05', new DateTimeZone('UTC'));
    for ($i = 0; $i < $n; $i++) { $c = copy_of($dt); $c->modify('+1 year'); }
    $im = copy_of(new DateTimeImmutable('2021-01-01', new DateTimeZone('UTC')));
    return [$dt->format('Y'), $c->format('Y'), $im->format('Y'), copy_of(new DateTimeZone('Europe/Brussels'))->getName()];
});
class PrivateClone { private function __clone() {} public static function make() { return new self; } public function dup() { return clone $this; } }
t('private-clone', function ($n) {
    $r = get_class(PrivateClone::make()->dup());
    return [$r, copy_of(PrivateClone::make())];
});
class ProtectedClone { protected function __clone() { echo "protected clone\n"; } }
class ProtectedChild extends ProtectedClone { public function dup() { return clone $this; } }
t('protected-clone', fn ($n) => get_class((new ProtectedChild)->dup()));
class Thrower { public $x = 1; public function __clone() { throw new RuntimeException('no clone'); } public function __destruct() { echo "destruct\n"; } }
class Thrower2 { public $x = 1; public function __clone() { throw new RuntimeException('no clone 2'); } }
t('throwing-clone', function ($n) {
    $r = [];
    foreach ([new Thrower, new Thrower2] as $t) {
        try { $y = clone $t; $r[] = 'not here'; } catch (RuntimeException $e) { $r[] = $e->getMessage() . '@' . $e->getLine(); $r[] = isset($y); }
    }
    return $r;
});
class Refs { public $a = 1; public $b; }
t('references', function ($n) {
    $r = new Refs; $r->b = &$r->a; $c = clone $r; $c->a = 5;
    $x = 1; $r2 = new Refs; $r2->a = &$x; $c2 = clone $r2; $c2->a = 9;
    return [$r->a, $r->b, $c->a, $c->b, $x];
});
class Point { public function __construct(public readonly int $x = 0, public readonly int $y = 0) {} public function withX($x) { return clone($this, ['x' => $x]); } }
t('clone-with', fn ($n) => (new Point(1, 2))->withX(5));
class ReadonlyClone { public function __construct(public readonly array $items = []) {} public function __clone() { $this->items = ['cloned']; } }
t('readonly-clone', fn ($n) => copy_of(new ReadonlyClone([1]))->items);
enum Suit { case Hearts; }
t('uncloneable', function ($n) {
    $r = [];
    foreach ([Suit::Hearts, function () {}, (function () { yield 1; })(), new Exception('e'), 5] as $v) {
        try { $z = copy_of($v); $r[] = 'cloned ' . get_class($z); } catch (Error $e) { $r[] = get_class($e) . ': ' . $e->getMessage(); }
    }
    return $r;
});
class WithDestructor { public function __destruct() { echo "destruct\n"; } }
t('destructor', function ($n) { $d = new WithDestructor; $x = clone $d; echo "cloned\n"; $x = null; echo "released\n"; return 1; });
t('std-class', function ($n) {
    $o = new stdClass; $o->a = [1]; $o->b = new stdClass;
    $c = copy_of($o); $c->a[] = 2; $c->b->x = 1;
    return [$o->a, $c->a, isset($o->b->x)];
});
t('spl', function ($n) {
    $a = new ArrayObject([1, 2]); $b = copy_of($a); $b[] = 3;
    $s = new SplObjectStorage; $s[new stdClass] = 1; $t = copy_of($s);
    return [count($a), count($b), count($t)];
});
class Traced { public function __clone() { foreach (debug_backtrace() as $f) { echo ($f['class'] ?? ''), ($f['type'] ?? ''), $f['function'], '@', $f['line'] ?? '?', "\n"; } } }
t('backtrace', function ($n) { copy_of(new Traced); return 1; });
class LazyClone { public $v = 1; }
t('lazy', function ($n) {
    $r = new ReflectionClass(LazyClone::class);
    $ghost = $r->newLazyGhost(function ($o) { echo "ghost init\n"; $o->v = 7; });
    $proxy = $r->newLazyProxy(function ($o) { echo "proxy init\n"; $i = new LazyClone; $i->v = 8; return $i; });
    $a = copy_of($ghost); $b = copy_of($proxy);
    return [$a->v, $b->v, get_class($b)];
});
class UnsetTyped { public int $t = 1; public function __get($n) { return 7; } }
t('unset-typed', function ($n) { $u = new UnsetTyped; unset($u->t); $c = copy_of($u); return $c->t; });
class Who { public $who; public function __clone() { $this->who = static::class; } }
class WhoChild extends Who {}
t('static-in-clone', fn ($n) => copy_of(new WhoChild)->who);
class Deep { public $child; public function __construct() { $this->child = new stdClass; } public function __clone() { $this->child = clone $this->child; } }
t('deep-clone', function ($n) { $a = new Deep; $b = copy_of($a); $b->child->x = 1; return isset($a->child->x); });
class GeneratorClone { public $v = 1; public function __clone() { $this->v = 2; yield 1; } }
t('generator-clone', fn ($n) => get_class(copy_of(new GeneratorClone)));
t('fiber', function ($n) {
    $f = new Fiber(function () {
        $k = new class { public $v = 0; public function __clone() { $this->v = Fiber::suspend('in clone'); } };
        $c = clone $k;
        return $c->v;
    });
    $s = $f->start(); $f->resume(42);
    return [$s, $f->getReturn()];
});
