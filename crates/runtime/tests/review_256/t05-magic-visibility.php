<?php
require __DIR__ . '/driver.php';

class M {
    private $data = []; public $real = 1; private $priv = 5; protected $prot = 6;
    function __get($n) { echo "get $n\n"; return $this->data[$n] ?? null; }
    function __set($n, $v) { echo "set $n\n"; $this->data[$n] = $v; }
    function __isset($n) { echo "isset $n\n"; return isset($this->data[$n]); }
    function __unset($n) { echo "unset $n\n"; unset($this->data[$n]); }
    function inside() { return $this->priv + $this->prot; }
}
class Plain { private $priv = 5; protected $prot = 6; public $p = 1; function priv() { return $this->priv; } }
class Sub extends Plain { private $priv = 50; function mine() { return $this->priv + $this->prot; } }
#[AllowDynamicProperties] class Dyn { public $p = 1; }
class H {
    public int $x = 1 { get => $this->x * 2; set(int $v) { $this->x = $v + 1; } }
    public string $virt { get => 'v' . $this->y; }
    public int $y = 3;
}
class Asym { public private(set) int $c = 0; function inc() { $this->c++; return $this->c; } }
class St { static $count = 0; public static int $typed = 0; static function inc() { return ++static::$count; } }
class St2 extends St { static $count = 100; }

t('magic-after-unset', function (int $n) { $o = new M; $s = 0; for ($i = 0; $i < $n; $i++) { if ($i == 2) { unset($o->real); } $s += (int) $o->real; } return $s; }, [1, 3, 300]);
t('magic-set-get', function (int $n) { $o = new M; $s = 0; for ($i = 0; $i < $n; $i++) { $o->dyn = $i; $s += $o->dyn; $s += isset($o->dyn) ? 1 : 0; } return $s; }, [1, 3, 300]);
t('magic-private-outside', function (int $n) { $o = new M; $s = 0; for ($i = 0; $i < $n; $i++) { $s += (int) $o->priv; $s += $o->inside(); } return $s; }, [1, 3, 300]);
t('private-outside', function (int $n) { $o = new Plain; $s = 0; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $s += $o->priv; } $s += $o->p; } return $s; });
t('protected-outside', function (int $n) { $o = new Plain; $s = 0; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->prot = 1; } $s += $o->p; } return $s; });
t('shadowed-private', function (int $n) { $o = new Sub; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->mine() + $o->priv(); } return $s; });
t('dynamic-deprecated', function (int $n) { $o = new Plain; for ($i = 0; $i < $n; $i++) { $o->{'d' . ($i % 2)} = $i; $o->fresh = $i; } return json_encode(get_object_vars($o)); }, [1, 3, 300]);
t('dynamic-allowed', function (int $n) { $o = new Dyn; $s = 0; for ($i = 0; $i < $n; $i++) { $o->extra = $i; $s += $o->extra; $o->extra++; } return $s . json_encode(get_object_vars($o)); });
t('undefined-read', function (int $n) { $o = new Dyn; $s = 0; for ($i = 0; $i < $n; $i++) { $s += (int) $o->nope; } return $s; }, [1, 3, 300]);
t('undefined-increment', function (int $n) { $o = new Dyn; for ($i = 0; $i < $n; $i++) { $o->fresh++; $o->other += 2; } return json_encode(get_object_vars($o)); }, [1, 3, 300]);
t('hooks', function (int $n) { $o = new H; $s = 0; for ($i = 0; $i < $n; $i++) { $o->x = $i; $s += $o->x; $o->y = $i; $s += strlen($o->virt); $o->x++; $o->x += 2; } return $s . ':' . $o->x; });
t('asymmetric-inside', function (int $n) { $o = new Asym; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->inc() + $o->c; } return $s; });
t('asymmetric-outside', function (int $n) { $o = new Asym; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->c++; } } return $o->c; });
t('asymmetric-outside-assign', function (int $n) { $o = new Asym; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->c = 5; } } return $o->c; });
t('reference-property', function (int $n) { $o = new Dyn; $x = 1; $o->p = &$x; $s = 0; for ($i = 0; $i < $n; $i++) { $o->p += 2; $x++; $s += $o->p; $o->p++; } return "$s:$x"; });
t('reference-to-typed', function (int $n) { $o = new Asym; $h = new H; $r = &$h->y; $s = 0; for ($i = 0; $i < $n; $i++) { $r++; $s += $h->y; if ($i == 2) { $r = 'abc'; } } return $s; });
t('static-properties', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += St::inc() + St2::inc(); St::$typed++; St::$count += 2; } return $s . ':' . St::$count . ':' . St2::$count . ':' . St::$typed; });
t('static-typed-bad', function (int $n) { for ($i = 0; $i < $n; $i++) { if ($i == 2) { St::$typed = 'abc'; } } return St::$typed; });
t('object-property-is-object', function (int $n) { $o = new Dyn; $o->p = new Dyn; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->p++; } } return 1; });
t('property-on-null', function (int $n) { $o = null; $s = 0; for ($i = 0; $i < $n; $i++) { $s += (int) $o->p; } return $s; }, [1, 3, 300]);
t('write-on-null', function (int $n) { $o = null; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->p = 1; } } return 1; });
t('nullsafe', function (int $n) { $list = [new Dyn, null]; $s = 0; for ($i = 0; $i < $n; $i++) { $s += (int) $list[$i % 2]?->p; } return $s; });
echo "done\n";
