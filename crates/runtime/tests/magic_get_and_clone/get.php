<?php
// `$object->name` that calls `__get`, entered by the interpreter loop.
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

class Model
{
    protected array $attributes = ['name' => 'Ann', 'age' => 3];
    private $secret = 'hidden';
    protected $prot = 'protected';
    public $pub = 'public';
    public int $typed;

    public function __get($key)
    {
        echo "__get($key)\n";
        if ($key === 'self') { $v = $this->self; return $v; }
        if ($key === 'via') { $v = $this->name; return "$v+"; }
        if ($key === 'boom') { throw new RuntimeException('boom'); }
        if ($key === 'frames') {
            $out = [];
            foreach (debug_backtrace() as $f) {
                $out[] = ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . '(' . json_encode($f['args'] ?? []) . ')@' . ($f['line'] ?? '?');
            }
            return $out;
        }
        if ($key === 'trace') { return (new Exception('x'))->getTraceAsString(); }
        return $this->attributes[$key] ?? null;
    }

    public function inside()
    {
        $a = $this->secret; $b = $this->prot; $c = $this->name;
        return [$a, $b, $c];
    }
}

t('undeclared', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $a = $m->name; $b = $m->age; $c = $m->missing; $r = [$a, $b, $c]; }
    return $r;
});
t('out-of-scope', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) { $s = $m->secret; $p = $m->prot; $q = $m->pub; $r = [$s, $p, $q]; }
    return $r;
});
t('in-scope', fn ($n) => (new Model)->inside());
t('same-name-recursion', function ($n) { $m = new Model; $x = $m->self; return $x; });
t('other-name-recursion', function ($n) { $m = new Model; $x = $m->via; return $x; });
t('exception-pops-guard', function ($n) {
    $m = new Model; $r = [];
    for ($i = 0; $i < $n; $i++) {
        try { $x = $m->boom; } catch (RuntimeException $e) { $r[] = $e->getMessage() . '@' . $e->getLine(); }
        $x = $m->via; $r[] = $x;
    }
    return $r;
});
t('backtrace', function ($n) { $m = new Model; $x = $m->frames; return $x; });
t('exception-trace', function ($n) { $m = new Model; $x = $m->trace; return $x; });
t('dynamic-property-wins', function ($n) {
    $m = new Model; $m->dyn = 5; $a = $m->dyn; $m2 = new Model; $b = $m2->dyn;
    return [$a, $b];
});
t('uninitialized-typed', function ($n) { $m = new Model; $x = $m->typed; return $x; });
t('unset-typed', function ($n) { $m = new Model; unset($m->typed); $x = $m->typed; return $x; });
t('unset-untyped', function ($n) { $m = new Model; unset($m->pub); $x = $m->pub; return $x; });
t('quiet-modes', function ($n) {
    $m = new Model;
    return [isset($m->name), $m->name ?? 'd', empty($m->name), isset($m->nope), $m->nope ?? 'd'];
});

class Holder
{
    public $model;
    public $rows;
    public function __construct() { $this->model = new Model; $this->rows = [new Model, new Model]; }
    public function both() { $a = $this->model->name; $b = $this->model->age; return [$a, $b]; }
}
t('chained', function ($n) {
    $h = new Holder; $r = [];
    for ($i = 0; $i < $n; $i++) { $a = $h->model->name; $b = $h->rows[$i % 2]->age; $r = [$a, $b, $h->both()]; }
    return $r;
});

class Typed { public function __get(string $n): int { echo "T($n)\n"; return strlen($n); } }
t('typed', function ($n) { $t = new Typed; $s = 0; for ($i = 0; $i < $n; $i++) { $x = $t->abcd; $s += $x; } return $s; });
class BadReturn { public function __get(string $n): int { return "x$n"; } }
t('bad-return', function ($n) { $b = new BadReturn; $x = $b->q; return $x; });
class CoercedReturn { public function __get(string $n): string { return 42; } }
t('coerced-return', function ($n) { $b = new CoercedReturn; $x = $b->q; return $x; });
class ByReference { private $d = ['a' => 1]; public function &__get($n) { return $this->d[$n]; } }
t('by-reference', function ($n) { $r = new ByReference; $x = $r->a; return $x; });
class Generates { public function __get($n) { yield $n; yield 2; } }
t('generator', function ($n) { $g = new Generates; $x = $g->abc; return iterator_to_array($x); });

class Pair
{
    public $other;
    public function __get($n)
    {
        echo "Pair::__get($n)\n";
        if (!$this->other) { return 'leaf'; }
        $o = $this->other; $v = $o->x;
        return "$v!";
    }
}
t('guard-per-object', function ($n) { $a = new Pair; $b = new Pair; $a->other = $b; $b->other = $a; $x = $a->x; return $x; });

class WithStatic { public static $s = 1; public function __get($n) { return "magic $n"; } }
t('static-same-name', function ($n) { $o = new WithStatic; $x = $o->s; return $x; });
class ParentPrivate { private $hid = 'p'; }
class ChildMagic extends ParentPrivate { public function __get($n) { return "C::$n"; } }
t('parent-private', function ($n) { $o = new ChildMagic; $x = $o->hid; $o->hid = 'dyn'; $y = $o->hid; return [$x, $y]; });
class OnThis { public function __get($n) { return "S$n"; } public function read() { $x = $this->zz; return $x; } }
t('this', fn ($n) => (new OnThis)->read());
class Declared { public $name = 'declared'; }
t('polymorphic', function ($n) {
    $r = [];
    foreach ([new Model, new Declared, new Model, new Declared] as $o) { $x = $o->name; $r[] = $x; }
    return $r;
});
class Nested
{
    public function __get($n)
    {
        if ($n === 'a') { $x = $this->b; return "a<$x>"; }
        if ($n === 'b') { $x = $this->c; return "b<$x>"; }
        return $n;
    }
}
t('nested', function ($n) { $d = new Nested; $x = $d->a; return $x; });
class Released { public function __destruct() { echo "destruct\n"; } }
class GivesObject { public function __get($n) { return new Released; } }
t('result-destructor', function ($n) { $g = new GivesObject; $x = $g->foo; echo "got\n"; $x = null; echo "after\n"; return 1; });
class Lazy { public $v = 1; public function __get($n) { return "lazy $n"; } }
t('lazy', function ($n) {
    $r = new ReflectionClass(Lazy::class);
    $ghost = $r->newLazyGhost(function ($o) { echo "init\n"; });
    $x = $ghost->nope;
    $proxy = $r->newLazyProxy(function ($o) { echo "proxy init\n"; return new Lazy; });
    $y = $proxy->nope;
    return [$x, $y];
});
t('fiber', function ($n) {
    $f = new Fiber(function () { $m = new class { public function __get($n) { $x = Fiber::suspend($n); return "got $x"; } }; $a = $m->foo; $b = $m->bar; return [$a, $b]; });
    $s1 = $f->start(); $s2 = $f->resume(1); $f->resume(2);
    return [$s1, $s2, $f->getReturn()];
});
