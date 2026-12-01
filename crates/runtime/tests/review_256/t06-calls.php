<?php
require __DIR__ . '/driver.php';

class Base {
    public $v = 1;
    function get() { return $this->v; }
    function id($x) { return $x; }
    function five() { return 5; }
    function typed(int $x): int { return $x; }
    function ret(): string { return $this->v; }
    function retInt(): int { return $this->v; }
    function def($x = 3, ...$rest) { return $x + count($rest); }
    function inc(&$x) { $x++; }
    function args() { return count(func_get_args()); }
    function depth() { return count(debug_backtrace()); }
    function boom($i) { if ($i == 2) { throw new RuntimeException("boom$i"); } return $i; }
    function fact($n) { return $n < 2 ? 1 : $n * $this->fact($n - 1); }
    function arr() { return $this->list; }
    public $list = [1, 2];
    static function make() { return new static; }
    static function name() { return static::class; }
    static function selfName() { return self::class; }
    function __call($n, $a) { return "call:$n:" . count($a); }
    static function __callStatic($n, $a) { return "static:$n"; }
    private function hidden() { return 'hidden'; }
    function me(): static { return $this; }
    function nothing(): void { $this->v++; }
}
class Kid extends Base { function get() { return $this->v * 10; } function five() { return 6; } }
class Other { public $v = 7; function get() { return 'other'; } }

t('polymorphic', function (int $n) { $objs = [new Base, new Kid, new Base, new Other]; $s = ''; for ($i = 0; $i < $n; $i++) { $s .= $objs[$i % 4]->get(); } return md5($s) . strlen($s); });
t('late-class-change', function (int $n) { $b = new Base; $k = new Kid; $s = 0; for ($i = 0; $i < $n; $i++) { $o = $i < $n - 2 ? $b : $k; $s += $o->five() + $o->get(); } return $s; });
t('typed-coercion', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->typed("$i") + $o->typed($i * 1.0) + $o->typed(true); } return $s; });
t('typed-bad', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->typed($i == 2 ? 'x' : $i); } return $s; });
t('typed-fraction', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->typed($i == 2 ? 1.5 : $i); } return $s; });
t('typed-null', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->typed($i == 2 ? null : $i); } return $s; });
t('too-few', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i == 2 ? $o->id() : $o->id($i); } return $s; });
t('too-few-typed', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i == 2 ? $o->typed() : $o->typed($i); } return $s; });
t('extra-named-spread', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->id($i, 2, 3) + $o->id(x: $i) + $o->id(...[$i]) + $o->def() + $o->def($i, 1, 2) + $o->args(1, 2); } return $s; });
t('return-coercion', function (int $n) { $o = new Base; $s = ''; for ($i = 0; $i < $n; $i++) { $o->v = $i; $s = $o->ret(); } return gettype($s) . $s; });
t('return-bad', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $o->v = $i == 2 ? 'x' : $i; $s += $o->retInt(); } return $s; });
t('return-float-to-int', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $o->v = $i == 2 ? 2.0 : $i; $r = $o->retInt(); $s .= gettype($r)[0]; } return md5($s) . substr($s, 0, 5); });
t('magic-call', function (int $n) { $o = new Base; $s = ''; for ($i = 0; $i < $n; $i++) { $s = $o->missing($i) . $o->hidden() . Base::nope(); } return $s; });
t('null-receiver', function (int $n) { $list = [new Base, new Base, null]; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $list[$i % 3]->get(); } return $s; });
t('int-receiver', function (int $n) { $list = [new Base, new Base, 5]; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $list[$i % 3]->five(); } return $s; });
t('by-reference', function (int $n) { $o = new Base; $x = 0; for ($i = 0; $i < $n; $i++) { $o->inc($x); } return $x; });
t('statics', function (int $n) { $s = ''; for ($i = 0; $i < $n; $i++) { $s = get_class(Kid::make()) . get_class(Base::make()) . Kid::name() . Base::name() . Kid::selfName(); } return $s; });
t('backtrace-depth', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->depth(); } return $s; });
t('exception-trace', function (int $n) { $o = new Base; $s = 0; try { for ($i = 0; $i < $n; $i++) { $s += $o->boom($i); } } catch (RuntimeException $e) { return $e->getMessage() . '@' . $e->getLine() . '#' . count($e->getTrace()) . ':' . $e->getTrace()[0]['function'] . ':' . $e->getTrace()[0]['line'] . json_encode($e->getTrace()[0]['args'] ?? 'noargs'); } return $s; });
t('exception-in-loop', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { try { $s += $o->boom($i % 4); } catch (RuntimeException $e) { $s += 100; } finally { $s += 1; } } return $s; });
t('finally-flow', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { try { if ($i % 3 == 0) { continue; } if ($i == 250) { break; } $s += $o->five(); } finally { $s += 1000; } } return $s; });
t('recursion', function (int $n) { $o = new Base; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->fact($i % 15); } return $s; });
t('deep-recursion', function (int $n) { $o = new Base; return strlen((string) $o->fact($n)); }, [1, 3, 300, 5000]);
t('array-copy-on-write', function (int $n) { $o = new Base; $t = 0; for ($i = 0; $i < $n; $i++) { $a = $o->arr(); $a[] = $i; $t += count($a) + count($o->list); } return $t; });
t('chained', function (int $n) { $o = new Base; for ($i = 0; $i < $n; $i++) { $o->me()->me()->nothing(); $r = $o->nothing(); } return $o->v . var_export($r, true); });
t('closures', function (int $n) { $o = new Base; $f = fn($x) => $x + $o->v; $g = $o->get(...); $h = [$o, 'five']; $k = static fn() => 1; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $f($i) + $g() + $h() + $k() + call_user_func([$o, 'id'], $i); } return $s; });
t('callable-strings', function (int $n) { $s = ''; $m = 'get'; $c = 'Kid'; for ($i = 0; $i < $n; $i++) { $o = new $c; $s = $o->$m() . $c::name() . [$c, 'name']() . 'Base::selfName'(); } return $s; });
echo "done\n";
