<?php
require __DIR__ . '/driver.php';

class N { public $x; function __construct($x = 0) { $this->x = $x; } }
class P { function __construct(public int $a = 0, public float $b = 1.5, public readonly string $c = 'd', protected ?array $d = null) {} function d() { return $this->d; } }
class Q extends P {}
class Rr extends P { public $extra = [1, 2]; function __construct($a) { parent::__construct($a); $this->extra[] = $a; } }
class Th { function __construct($i) { if ($i % 3 == 2) { throw new Exception("e$i"); } } function __destruct() { echo "dtor\n"; } }
class Priv { private function __construct() {} static function make() { return new self; } }
abstract class Abs { function __construct(public $v = 1) {} }
interface I {}
enum E { case A; }
class Arr { public $items = []; public $cfg = ['a' => 1, 'n' => [1]]; public $o = null; const X = 5; public $k = self::X * 2; }
class WithNew { function __construct(public N $n = new N(9), public array $list = []) {} }
class ByRef { function __construct(public array &$ref) {} }
class Cl { public $o; public $n = 0; function __construct() { $this->o = new N(1); } function __clone() { $this->o = clone $this->o; $this->n++; } }
class RoClone { function __construct(public readonly int $v) {} function with(int $v): static { return new static($v); } }
class NoCtor { public $a = 1; public int $t = 2; public $arr = [3]; }
class Hooked { function __construct(public int $x = 0 { set => $value * 2; }) {} }
final class Fin { function __construct(public $a, public $b = null) {} }

t('promoted', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new P($i); $s += $o->a + $o->b; } return $s . $o->c . gettype($o->b) . var_export($o->d(), true); });
t('promoted-coercion', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new P("$i", $i, $i, [$i]); $s += $o->a + $o->b; } return $s . gettype($o->a) . gettype($o->b) . gettype($o->c) . json_encode($o->d()); });
t('promoted-named', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new P(b: $i, a: 2); $s += $o->a + $o->b; $q = new P(...['a' => $i]); $s += $q->a; } return $s; });
t('promoted-bad', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new P($i == 2 ? 'x' : $i); $s += $o->a; } return $s; });
t('promoted-readonly-write', function (int $n) { for ($i = 0; $i < $n; $i++) { $o = new P($i); if ($i == 2) { $o->c = 'z'; } } return $o->c; });
t('inherited-ctor', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new Q($i, 2); $r = new Rr($i); $s += $o->a + $o->b + $r->a + count($r->extra); } return $s . get_class($o); });
t('ctor-throws', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { try { $o = new Th($i); $s++; } catch (Exception $e) { $s += 100; } } $o = null; return $s; }, [1, 3, 300]);
t('private-ctor', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = Priv::make(); $s++; if ($i == 2) { $o = new Priv; } } return $s; });
t('abstract', function (int $n) { for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o = new Abs; } } return 1; });
t('interface', function (int $n) { for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o = new I; } } return 1; });
t('enum', function (int $n) { for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o = new E; } } return 1; });
t('missing-class', function (int $n) { for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o = new Nope; } } return 1; });
t('too-few', function (int $n) { for ($i = 0; $i < $n; $i++) { $o = $i == 2 ? new Fin : new Fin($i); } return 1; });
t('array-defaults-fresh', function (int $n) { $t = 0; $first = new Arr; for ($i = 0; $i < $n; $i++) { $o = new Arr; $o->items[] = $i; $o->cfg['n'][] = $i; $o->cfg['b'] = $i; $t += count($o->items) + count($o->cfg) + count($o->cfg['n']) + $o->k; } return $t . json_encode($first); });
t('new-in-initializer', function (int $n) { $s = 0; $seen = []; for ($i = 0; $i < $n; $i++) { $o = new WithNew; $o->n->x += $i; $s += $o->n->x; $o->list[] = 1; $s += count($o->list); } return $s; });
t('by-ref-promoted', function (int $n) { $a = []; for ($i = 0; $i < $n; $i++) { $o = new ByRef($a); $o->ref[] = $i; } return count($a); });
t('clone', function (int $n) { $o = new Cl; $s = 0; for ($i = 0; $i < $n; $i++) { $c = clone $o; $c->o->x += $i; $s += $c->n + $o->o->x + $c->o->x; } return $s; });
t('readonly-wither', function (int $n) { $o = new RoClone(0); for ($i = 0; $i < $n; $i++) { $o = $o->with($o->v + $i); } return $o->v; });
t('no-ctor', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new NoCtor; $o->arr[] = $i; $o->a += $i; $s += $o->a + $o->t + count($o->arr); $p = new NoCtor(1, 2, 3); } return $s; });
t('hooked-promoted', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new Hooked($i); $s += $o->x; } return $s; });
t('anonymous', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new class($i) { function __construct(public int $v) {} function get() { return $this->v; } }; $s += $o->get(); } return $s; });
t('variable-class', function (int $n) { $s = 0; $names = ['N', 'Fin', 'NoCtor']; for ($i = 0; $i < $n; $i++) { $c = $names[$i % 3]; $o = new $c($i); $s += spl_object_id($o) > 0 ? 1 : 0; } return $s; });
t('new-without-assign', function (int $n) { for ($i = 0; $i < $n; $i++) { new Th($i * 3); new N; } return 1; }, [1, 3, 300]);
echo "done\n";
