<?php
// `$this->values[$object]` and deeper, through a WeakMap held in a
// property, as Laravel's `Illuminate\Support\Once` keeps its values.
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
            $r = get_class($e) . ':' . preg_replace('/#\d+/', '#N', $e->getMessage()) . '@' . $e->getLine();
        }
        $o = ob_get_clean();
        echo "$name n=$n r=", json_encode($r), " out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}

final class Once
{
    public function __construct(protected WeakMap $values) {}

    public function value(object $object, string $hash, callable $make)
    {
        if (! isset($this->values[$object])) {
            $this->values[$object] = [];
        }
        if (isset($this->values[$object][$hash])) {
            return $this->values[$object][$hash]['value'];
        }
        $value = $make();
        $this->values[$object][$hash] = ['value' => $value, 'objects' => []];
        return $value;
    }
    public function get($o) { return $this->values[$o]; }
    public function set($o, $v) { $this->values[$o] = $v; return $this->values[$o]; }
    public function has($o) { return isset($this->values[$o]); }
    public function hasNested($o, $k) { return isset($this->values[$o][$k]); }
    public function isEmpty($o) { return empty($this->values[$o]); }
    public function emptyNested($o, $k) { return empty($this->values[$o][$k]); }
    public function coalesce($o) { return $this->values[$o] ?? 'default'; }
    public function coalesceNested($o, $k) { return $this->values[$o][$k] ?? 'default'; }
    public function drop($o) { unset($this->values[$o]); return count($this->values); }
    public function nested($o, $k) { return $this->values[$o][$k]; }
    public function setNested($o, $k, $v) { $this->values[$o][$k] = $v; return $this->values[$o]; }
    public function append($o, $v) { $this->values[$o][] = $v; return $this->values[$o]; }
    public function deep($o, $a, $b, $v) { $this->values[$o][$a][$b] = $v; return $this->values[$o]; }
    public function count() { return count($this->values); }
    public function map() { return $this->values; }
}

t('once', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $b = new ArrayObject; $made = 0; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r[] = $once->value($a, 'h1', function () use (&$made) { return ++$made; });
        $r[] = $once->value($b, 'h1', function () use (&$made) { return ++$made; });
        $r[] = $once->value($a, 'h2', fn() => null);
        $r[] = $once->value($a, 'h2', function () use (&$made) { return ++$made; });
        $r[] = $once->value($once, 'self', fn() => 'self');
    }
    return [array_slice($r, 0, 10), $made, $once->count()];
});
t('get set isset empty coalesce', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $b = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [$once->has($a), $once->isEmpty($a), $once->coalesce($a)];
        $once->set($a, $i);
        $once->set($b, null);
        $r[] = [$once->has($a), $once->isEmpty($a), $once->coalesce($a), $once->get($a)];
        $r[] = [$once->has($b), $once->isEmpty($b), $once->coalesce($b), $once->get($b)];
        $once->set($a, 0);
        $r[] = [$once->has($a), $once->isEmpty($a), $once->coalesce($a)];
        $r[] = $once->drop($a);
        $r[] = $once->drop($a);
        $r[] = [$once->has($a), $once->coalesce($a)];
    }
    return $r;
});
t('nested', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $once->set($a, ['k' => 1, 'z' => null, 'e' => '']);
        $r = [$once->nested($a, 'k'), $once->hasNested($a, 'k'), $once->hasNested($a, 'z'), $once->hasNested($a, 'x'),
            $once->emptyNested($a, 'e'), $once->emptyNested($a, 'k'), $once->coalesceNested($a, 'z'), $once->coalesceNested($a, 'x')];
        $r[] = $once->setNested($a, 'k', $i);
        $r[] = $once->setNested($a, 'new', [$i]);
        $r[] = $once->append($a, 'tail');
        $r[] = $once->deep($a, 'd', 'e', $i);
        $c = new stdClass;
        $r[] = [$once->hasNested($c, 'k'), $once->coalesceNested($c, 'k'), $once->emptyNested($c, 'k')];
    }
    return $r;
});
t('copy on write', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $kept = $once->set($a, ['x' => 1]);
        $once->setNested($a, 'x', 2);
        $alias = [3];
        $once->set($a, $alias);
        $once->append($a, 4);
        $r = [$kept, $alias, $once->get($a)];
    }
    return $r;
});
t('missing key read', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass;
    for ($i = 0; $i < $n; $i++) { $once->get($a); }
});
t('missing key nested write', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass;
    for ($i = 0; $i < $n; $i++) { $once->setNested($a, 'k', 1); }
});
t('missing key nested read', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass;
    for ($i = 0; $i < $n; $i++) { $once->nested($a, 'k'); }
});
t('non-object key read', function ($n) {
    $once = new Once(new WeakMap);
    for ($i = 0; $i < $n; $i++) { $once->get('key'); }
});
t('non-object key isset', function ($n) {
    $once = new Once(new WeakMap);
    for ($i = 0; $i < $n; $i++) { $once->has(1); }
});
t('non-object key coalesce', function ($n) {
    $once = new Once(new WeakMap);
    for ($i = 0; $i < $n; $i++) { $once->coalesce(null); }
});
t('non-object key write', function ($n) {
    $once = new Once(new WeakMap);
    for ($i = 0; $i < $n; $i++) { $once->set('key', 1); }
});
t('non-object key unset', function ($n) {
    $once = new Once(new WeakMap);
    for ($i = 0; $i < $n; $i++) { $once->drop(1.5); }
});
t('scalar entry nested write', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $once->set($a, 'text');
    for ($i = 0; $i < $n; $i++) { $once->append($a, 1); }
});
t('null entry nested write', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $r = null;
    for ($i = 0; $i < $n; $i++) { $once->set($a, null); $r = $once->setNested($a, 'k', $i); }
    return $r;
});
t('reference entry', function ($n) {
    $once = new Once(new WeakMap); $a = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $map = $once->map();
        $list = ['x'];
        $map[$a] = null;
        $map[$a] = &$list;
        $once->append($a, $i);
        $once->setNested($a, 'k', 'v');
        $r = [$list, $once->get($a), $once->has($a)];
        unset($list);
    }
    return $r;
});
t('entry freed with its key', function ($n) {
    $once = new Once(new WeakMap); $r = [];
    for ($i = 0; $i < $n; $i++) {
        $key = new stdClass;
        $once->set($key, ['v' => $i]);
        $once->setNested($key, 'w', $i);
        $before = $once->count();
        unset($key);
        $r = [$before, $once->count()];
    }
    return $r;
});

class Holder
{
    public WeakMap $typed;
    public readonly WeakMap $readonly;
    public private(set) WeakMap $asymmetric;
    public $untyped;
    private WeakMap $hidden;
    public function __construct()
    {
        $this->typed = new WeakMap;
        $this->readonly = new WeakMap;
        $this->asymmetric = new WeakMap;
        $this->untyped = new WeakMap;
        $this->hidden = new WeakMap;
    }
}

#[AllowDynamicProperties]
class Dynamic {}

t('typed readonly asymmetric untyped dynamic properties', function ($n) {
    $h = new Holder; $d = new Dynamic; $d->map = new WeakMap; $s = new stdClass; $s->map = new WeakMap;
    $o = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        foreach (['typed', 'readonly', 'asymmetric', 'untyped'] as $p) {
            $h->$p[$o] = [$i];
            $h->$p[$o][] = $p;
        }
        $h->typed[$o]['k'] = 1; $h->readonly[$o]['k'] = 2; $h->asymmetric[$o]['k'] = 3; $h->untyped[$o]['k'] = 4;
        $d->map[$o] = [$i]; $d->map[$o]['k'] = 5; $s->map[$o] = $i; $s->map[$o] = [$s->map[$o]];
        $r = [$h->typed[$o], $h->readonly[$o], $h->asymmetric[$o], $h->untyped[$o], $d->map[$o], $s->map[$o],
            isset($h->readonly[$o]['k']), $h->untyped[$o]['x'] ?? 'none', isset($d->map[$o])];
        unset($h->typed[$o], $h->readonly[$o], $d->map[$o]);
        $r[] = [count($h->typed), count($h->readonly), count($d->map), isset($h->typed[$o])];
    }
    return $r;
});
t('private property from outside', function ($n) {
    $h = new Holder; $o = new stdClass;
    for ($i = 0; $i < $n; $i++) { $h->hidden[$o] = 1; }
});
t('uninitialized typed property', function ($n) {
    $h = (new ReflectionClass(Holder::class))->newInstanceWithoutConstructor(); $o = new stdClass;
    for ($i = 0; $i < $n; $i++) { $x = $h->typed[$o] ?? 'none'; }
    return $x;
});
t('array object and object storage properties', function ($n) {
    $h = new stdClass; $h->ao = new ArrayObject(['a' => 1]); $h->st = new SplObjectStorage; $o = new stdClass; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $h->ao['b'] = $i; $h->st[$o] = $i;
        $r = [$h->ao['a'], $h->ao['b'], isset($h->ao['a']), $h->ao['zz'] ?? 'none', $h->st[$o], isset($h->st[$o]), count($h->st)];
        unset($h->ao['b']);
        $r[] = count($h->ao);
    }
    return $r;
});
