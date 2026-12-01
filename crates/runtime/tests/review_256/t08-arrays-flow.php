<?php
require __DIR__ . '/driver.php';

class C {
    public $items = []; public $map = []; public $z; public $num = 5; public array $typed = []; public $sum = 0;
    function add($x) { $this->items[] = $x; return $this; }
    function at($i) { return $this->items[$i]; }
    function size() { return count($this->items); }
    function addTyped($x) { $this->typed[] = $x; }
    function gen($n) { for ($i = 0; $i < $n; $i++) { $this->sum += $i; yield $i => $this->size(); } }
    function refs() { foreach ($this->items as &$v) { $v *= 2; } }
    function counter() { static $c = 0; return ++$c; }
}
class AA implements ArrayAccess {
    public $d = [];
    function offsetExists($o): bool { return isset($this->d[$o]); }
    function offsetGet($o): mixed { return $this->d[$o] ?? 'none'; }
    function offsetSet($o, $v): void { if ($o === null) { $this->d[] = $v; } else { $this->d[$o] = $v; } }
    function offsetUnset($o): void { unset($this->d[$o]); }
}

t('push-copy-on-write', function (int $n) { $c = new C; $t = 0; for ($i = 0; $i < $n; $i++) { $c->items[] = $i; if ($i % 50 == 0) { $copy = $c->items; } $c->add($i); $t += count($copy) + $c->size(); } return $t; });
t('push-from-array', function (int $n) { $c = new C; $src = range(0, 9); for ($i = 0; $i < $n; $i++) { $c->items[] = $src[$i % 10]; $c->typed[] = $src[$i % 10]; $c->addTyped($src[$i % 10]); } return array_sum($c->items) . ':' . count($c->typed); });
t('push-from-missing-index', function (int $n) { $c = new C; $src = [1, 2]; for ($i = 0; $i < $n; $i++) { $c->items[] = $src[$i]; } return count($c->items); }, [1, 3, 30]);
t('read-missing-index', function (int $n) { $c = new C; $c->items = [1]; $s = 0; for ($i = 0; $i < $n; $i++) { $s += (int) $c->at($i % 2); } return $s; }, [1, 3, 30]);
t('autovivify-null', function (int $n) { $c = new C; for ($i = 0; $i < $n; $i++) { $c->z[] = $i; $c->map['k' . ($i % 3)][] = $i; } return count($c->z) . json_encode(array_map('count', $c->map)); });
t('push-to-scalar', function (int $n) { $c = new C; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $c->num[] = 1; } } return 1; });
t('push-to-string', function (int $n) { $c = new C; $c->z = 'abc'; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $c->z[] = 'd'; } } return 1; });
t('push-to-false', function (int $n) { $c = new C; $c->z = false; for ($i = 0; $i < $n; $i++) { $c->z[] = $i; } return count($c->z); }, [1, 3, 30]);
t('typed-array-bad', function (int $n) { $c = new C; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $c->typed = 'x'; } } return 1; });
t('array-access-property', function (int $n) { $c = new C; $c->z = new AA; $s = ''; for ($i = 0; $i < $n; $i++) { $c->z[] = $i; $c->z['k'] = $i; $s = $c->z['k'] . $c->z['nope'] . count($c->z->d); } return $s; });
t('counting-map', function (int $n) { $c = new C; for ($i = 0; $i < $n; $i++) { $k = 'k' . ($i % 7); $c->map[$k] = ($c->map[$k] ?? 0) + 1; $c->map[$i % 5] = $i; } return json_encode($c->map); });
t('reference-loop', function (int $n) { $c = new C; for ($i = 0; $i < $n; $i++) { $c->items[] = $i; } $c->refs(); $copy = $c->items; $c->refs(); return array_sum($c->items) . ':' . array_sum($copy); });
t('generator', function (int $n) { $c = new C; $s = 0; foreach ($c->gen($n) as $k => $v) { $c->add($k); $s += $k + $v; } return $s . ':' . $c->sum; });
t('static-variable', function (int $n) { $c = new C; $d = new C; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $c->counter() + $d->counter(); } return $s; });
t('sum-overflow', function (int $n) { $c = new C; $c->sum = PHP_INT_MAX - 3; for ($i = 0; $i < $n; $i++) { $c->sum += 2; } return gettype($c->sum) . $c->sum; });
t('string-append', function (int $n) { $c = new C; $c->z = ''; for ($i = 0; $i < $n; $i++) { $c->z .= $i; $alias = $c->z; $c->z .= 'x'; } return md5($c->z) . strlen($alias); });
t('include-in-function', function (int $n) { $total = 0; $obj = new C; include __DIR__ . '/inc-loop.php'; return $total . ':' . $obj->size() . ':' . (isset($fromInclude) ? $fromInclude : 'unset') . ':' . implode(',', array_keys(get_defined_vars())); }, [1, 3, 300]);
t('compact-extract', function (int $n) { $c = new C; $s = 0; for ($i = 0; $i < $n; $i++) { $c->add($i); extract(['s' => $s + $c->size()]); $v = compact('s', 'i'); } return json_encode($v); });
t('variable-variables', function (int $n) { $c = new C; $name = 'num'; $s = 0; for ($i = 0; $i < $n; $i++) { $c->$name += $i; $c->{'su' . 'm'}++; $v = 'c'; $s += $$v->num; } return $s . ':' . $c->sum; });
t('nested-objects', function (int $n) { $a = new C; $a->z = new C; $a->z->z = new C; for ($i = 0; $i < $n; $i++) { $a->z->z->items[] = $i; $a->z->num += $i; $a->z->z->sum++; } return $a->z->z->size() . ':' . $a->z->num . ':' . $a->z->z->sum; });
t('swap-object-mid-loop', function (int $n) { $a = new C; $b = new AA; $s = 0; for ($i = 0; $i < $n; $i++) { $o = $i == $n - 1 ? $b : $a; $o->d[] = $i; $s += count($o->d); } return $s; }, [1, 3, 300]);
echo "done\n";
