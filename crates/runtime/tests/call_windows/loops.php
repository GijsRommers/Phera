<?php
// Calls that throw half way or bind their arguments in unusual ways, and
// foreach loops left by every way out, with destructors showing the order.
declare(strict_types=0);
set_error_handler(function ($no, $str) { echo "[warn: $str]\n"; return true; });
class D { public function __construct(public string $n) { echo "+{$n} "; } public function __destruct() { echo "-{$this->n} "; } public function m(...$a) { return count($a); } }
function say($x) { echo "<$x>"; return $x; }
function boom($m = 'boom') { throw new RuntimeException($m); }
function nl() { echo "\n"; }
function f0() { return 'f0'; }
function f2($a, $b) { return "$a,$b"; }
function f3(int $a, string $b = 'B', ?array $c = null) { return "$a|$b|" . json_encode($c) . '|' . func_num_args(); }
function f7($a, $b, $c, $d, $e, $f, $g = 'G') { return implode('', func_get_args()) . $g; }
function fdef($a = PHP_INT_SIZE, $b = M_PI, $c = [1, 'k' => [2]], $d = self_const) { return json_encode([$a, round($b, 2), $c, $d]); }
const self_const = 'SC';
function fnew($a, D $d = new D('dflt')) { return $d->n; }
function ford($a = new D('d1'), $b = new D('d2')) { echo '(body)'; return $a->n . $b->n; }
function fvar($a, ...$r) { return $a . json_encode($r); }
function ftvar(int $a, int ...$r) { return $a + array_sum($r); }
function &fref(array &$a, $k) { return $a[$k]; }
function frefs(&$a, $b, &$c) { $a .= $b; $c[] = $a; }
function fvref(&...$xs) { foreach ($xs as &$x) $x++; }
function fargs($a, $b = 2) { $a = 9; return json_encode(func_get_args()); }
abstract class P { const C = 'pc'; protected static $count = 0;
  public function __construct(protected int $x = 1, public readonly string $s = self::C, array $o = []) { static::$count++; foreach ($o as $k => $v) $this->$k = $v; }
  public $dyn = null;
  public function poly($a, $b = null) { return static::class . ':' . $a . var_export($b, true); }
  public static function st($a, $b = self::C, ...$c) { return static::class . $a . $b . count($c); }
  public function fluent(int $n, string $t = '') : static { $this->x += $n; return $this; }
  public function x() { return $this->x; }
  public static function cnt() { return static::$count; }
  public function cl() { return function ($a, $b = 5) { return $this->x + $a + $b; }; }
  public function arrow($z) { return fn($a, $b, $c = 1) => $this->x + $a + $b + $c + $z; }
  public function iter(array $xs) { foreach ($xs as $x) { if ($x === 3) return $x; } return null; } }
class A extends P {} class B extends P { public function poly($a, $b = 'bb') { return 'B' . parent::poly($a, $b); } public function __construct($x = 7) { parent::__construct($x, 's' . $x, ['dyn' => $x]); } }
class C extends P { public function __construct() { echo 'C0 '; } }
class M { public function __call($n, $a) { return $n . json_encode($a); } public static function __callStatic($n, $a) { return '::' . $n . json_encode($a); } public function __invoke($a, $b = 'i') { return $a . $b; } }
for ($round = 0; $round < 3; $round++) {
  echo "== round $round\n";
  echo f2(say(1), say(2)), f2(f2(1, 2), f2(3, f2(4, 5))), f3(1), f3('2', 3), f3(1, 'x', [1]), f7(1, 2, 3, 4, 5, 6), f7(1, 2, 3, 4, 5, 6, 7), f7(...[1, 2, 3, 4, 5, 6]), "\n";
  echo fdef(), fdef(1), fdef(1, 2, 3, 4), fnew(1), fnew(1, new D('given')); nl();
  echo ford(); nl(); echo ford(new D('p1')); nl();
  echo fvar(1), fvar(1, 2, 3), fvar(...['a' => 1]), fvar(1, x: 2, y: 3), fvar(1, ...[2, 3], ...['z' => 4]), ftvar(1, 2, '3'); nl();
  try { ftvar(1, 2, 'zz'); } catch (TypeError $e) { echo $e->getMessage(); } nl();
  echo f3(c: [2], a: 4), f3(5, c: []), f3(...['a' => 1, 'c' => [3]]); nl();
  try { f3(b: 'x'); } catch (ArgumentCountError $e) { echo $e->getMessage(); } nl();
  try { f3(1, a: 2); } catch (Error $e) { echo $e->getMessage(); } nl();
  try { f2(1); } catch (ArgumentCountError $e) { echo preg_replace('/ in .* on line/', ' in F on line', $e->getMessage()); } nl();
  try { f3('abc'); } catch (TypeError $e) { echo preg_replace('/called in .*/', '', $e->getMessage()); } nl();
  echo fargs(1), fargs(1, 5), fargs(1, 2, 3, 4); nl();
  $a = 'q'; $c = null; frefs($a, 'r', $c); frefs($a, $a, $c); echo json_encode([$a, $c]); nl();
  $arr = [1, 2]; $r = &fref($arr, 1); $r = 8; unset($r); $u1 = 1; $u2 = 2; fvref($u1, $u2, $arr[0], $arr['new']['deep']); echo json_encode([$arr, $u1, $u2]); nl();
  // exceptions in the middle of argument evaluation
  foreach ([fn() => f2(new D('e1'), boom()), fn() => fvar(new D('e2'), new D('e3'), boom()), fn() => (new A(5))->poly(new D('e4'), boom()), fn() => new B(boom()), fn() => A::st(new D('e5'), boom()), fn() => fvar(new D('e6'), ...boom()), fn() => array_map(fn($d) => boom($d->n), [new D('e7')]), fn() => new D(boom()), fn() => f2(new D('e8'), $undef->x ?? boom())] as $i => $t) {
    try { $t(); } catch (RuntimeException $e) { echo $i, $e->getMessage(), count($e->getTrace()) > 0 ? 't' : 'f', ' '; unset($e); } } nl();
  echo f2($undefd, 1); nl();
  echo f2($i, $i++), f2($i++, $i), f2($i, $i = 3), $i; nl();
  // polymorphic, constructors, statics
  foreach ([new A, new B, new A(3), new B(9)] as $o) { echo $o->poly(1), $o->poly(1, 2), $o->poly(b: 3, a: 4), $o->fluent(2)->fluent(3, 'x')->x(), $o->s, $o->dyn ?? '-', ' '; } nl();
  echo A::st(1), B::st(1, 2), A::st(1, 2, 3, 4), B::st(c: 5, a: 6), P::st('z'); nl();
  $n = new C; echo (new A(x: 4, s: 'named'))->s, (new A(1, o: ['dyn' => 5]))->dyn, P::cnt() > 0; nl();
  try { new A('bad'); } catch (TypeError $e) { echo preg_replace('/called in .*/', '', $e->getMessage()); } nl();
  try { new P; } catch (Error $e) { echo $e->getMessage(); } nl();
  $f = (new A(10))->cl(); echo $f(1), $f(1, 2), $f(b: 3, a: 4); $g = (new B(20))->arrow(100); echo ' ', $g(1, 2), ' ', $g(1, 2, 3); nl();
  $by = 5; $h = function ($a, $b) use (&$by, $f) { $by += $a; return $f($a, $b) + $by; }; echo $h(1, 2), ' ', $h(3, 4), ' ', $by; nl();
  echo Closure::bind(fn($q, $w = 2) => $this->x + $q + $w, new A(50), P::class)(1); nl();
  $m = new M; echo $m->foo(1, 'x'), M::bar(), $m(1), $m(1, 2), $m->zip(...[1, 2]), $m->named(k: 1); nl();
  $fc = f2(...); echo $fc(1, 2); $fc = $m->zap(...); echo $fc(3); $fc = A::st(...); echo $fc(1), (strlen(...))('abc'); nl();
  echo call_user_func_array('f3', ['b' => 'n', 'a' => 1]), call_user_func([new B, 'poly'], 1), implode(array_map(null, [1])), implode(',', array_map(fn($a, $b) => $a . $b, [1, 2], [3, 4])); nl();
}
echo "== foreach\n";
function early(array $xs) { foreach ($xs as $x) { foreach ($xs as $k => $y) { if ($y > 1) return "$x$y$k"; } } }
function earlyobj() { foreach ([new D('i1'), new D('i2')] as $o) { $l = new D('loc'); return $o->n; } }
function thr(array $xs) { foreach ($xs as $x) { foreach ([new D('t1'), new D('t2')] as $d) { if ($x == 2) throw new LogicException("at $x"); } } }
function fin() { foreach ([1, 2, 3] as $x) { try { if ($x == 2) return "r$x"; continue; } finally { echo "f$x "; } } }
function brk() { $o = ''; foreach ([1, 2, 3] as $a) { foreach ([4, 5, 6] as $b) { if ($b == 5) continue 2; if ($a == 3) break 2; $o .= $a . $b; } } return $o; }
function refloop() { $a = [1, 2, 3]; foreach ($a as $k => &$v) { $v *= 2; if ($k == 0) $a[] = 10; } unset($v); return json_encode($a); }
function modify() { $a = [1, 2, 3]; foreach ($a as $k => $v) { $a[] = $v; unset($a[$k]); } return json_encode($a); }
function tryin() { $o = ''; foreach ([1, 2, 3] as $x) { try { foreach ([7, 8] as $y) { if ($x == 2) throw new Exception('in'); $o .= $y; } } catch (Exception $e) { $o .= 'c'; } $o .= $x; } return $o; }
function nestedcalls($n) { $s = 0; foreach ([1, 2] as $x) { if ($n > 0) $s += nestedcalls($n - 1); foreach ([3] as $y) $s += $x * $y; } foreach ([5] as $z) $s += $z; return $s; }
function afterloop(array $xs) { foreach ($xs as $x) {} return $x ?? 'none'; }
function nonarr($v) { foreach ($v as $q) echo 'never'; return 'ok'; }
function objiter($o) { $r = []; foreach ($o as $k => $v) $r[] = "$k=" . json_encode($v); return implode(',', $r); }
function temps() { foreach ((function () { return [new D('tmp1'), new D('tmp2')]; })() as $d) { echo $d->n, ' '; } echo 'end '; return 1; }
class It implements IteratorAggregate { public function __construct(private array $a) {} public function getIterator(): Iterator { foreach ($this->a as $k => $v) { echo 'y'; yield $k => $v; } } public function __destruct() { echo '-It '; } }
class Arr implements Iterator { private $i = 0; public function __construct(private $a) {} public function current(): mixed { echo 'C'; return $this->a[$this->i]; } public function key(): mixed { echo 'K'; return $this->i; } public function next(): void { echo 'N'; $this->i++; } public function rewind(): void { echo 'R'; $this->i = 0; } public function valid(): bool { echo 'V'; if ($this->i == 5) throw new Exception('valid'); return isset($this->a[$this->i]); } public function __destruct() { echo '-Arr '; } }
function itret($o) { foreach ($o as $k => $v) { if ($v == 2) return "$k:$v"; } }
function gen(array $xs) { try { foreach ($xs as $k => $x) { foreach ([$x, $x + 1] as $y) { $got = yield $k => $y; if ($got) echo "got$got "; } } } finally { echo 'genfin '; } return 'gr'; }
function outer(array $xs) { $r = yield from gen($xs); foreach ($xs as $x) { $g = gen([$x]); foreach ($g as $v) yield $v; } return $r; }
function genobj() { foreach ([new D('g1'), new D('g2')] as $d) { yield $d->n; } }
class Hook { public array $items = [1, 2]; public string $n { get { $s = ''; foreach ($this->items as $i) { $s .= $i; if ($i == 2) return $s; } return 'x'; } set { foreach ([1] as $z) $this->items[] = $value; } } }
function unwindcall() { foreach ([1, 2] as $x) { try { f2($x, thr([2])); } catch (LogicException $e) { echo $e->getMessage(), ' '; } } return 'uw'; }
function btloop() { foreach ([1] as $x) { foreach ([2] as $y) { return array_map(fn($f) => $f['function'] . count($f['args'] ?? []), debug_backtrace()); } } }
function incloop($f) { $s = ''; foreach ([1, 2] as $x) { $s .= include $f; } return $s; }
function dyn() { foreach (['p' => 1, 'q' => 2] as $k => $v) { $$k = $v; } foreach (compact('p', 'q') as $k => $v) echo $k, $v; return $p + $q; }
function fibloop($n) { foreach (range(1, $n) as $x) { foreach (['a', 'b'] as $y) { $r = Fiber::suspend("$x$y"); if ($r === 'stop') return "stopped$x$y"; } } return 'all'; }
function swapself() { $a = [1, 2, 3]; $b = &$a; $o = ''; foreach ($b as $k => &$v) { $o .= $v; if ($v == 2 && count($a) == 3) { $a = [7, 8]; } if (strlen($o) > 6) break; } return $o; }
$inc = tempnam(sys_get_temp_dir(), 'loop'); file_put_contents($inc, '<?php foreach ([1,2,3] as $zz) { if ($zz == 2) return $zz . $x; }');
for ($round = 0; $round < 3; $round++) {
  echo "-- $round\n";
  echo early([1, 2, 3]), ' ', earlyobj(), ' '; nl();
  try { thr([1, 2]); } catch (LogicException $e) { echo $e->getMessage(), ' '; } unset($e); nl();
  echo fin(), brk(), refloop(), modify(), tryin(), nestedcalls(4), afterloop([1, 2]), afterloop([]), swapself(); nl();
  echo nonarr(null), nonarr(5), nonarr('s'); nl();
  echo objiter((object) ['a' => 1, 'b' => [2]]), objiter(new It([1, 2])), objiter(new ArrayObject([3, 4])); nl();
  temps(); nl();
  echo itret(new It([1, 2, 3])); nl(); echo itret(new Arr([1, 2, 3])); nl();
  try { itret(new Arr([0, 0, 0, 0, 0, 0, 0])); } catch (Exception $e) { echo $e->getMessage(); } unset($e); nl();
  $g = gen([1, 5]); foreach ($g as $k => $v) { echo "$k$v "; if ($v == 5) break; } echo $g->send('S'), ' '; unset($g); nl();
  foreach (outer([1, 2]) as $v) echo $v, ' '; nl();
  foreach (genobj() as $v) { echo $v, ' '; if ($v === 'g1' && $round == 1) break; } nl();
  $g = gen([1, 2]); $g->next(); try { $g->throw(new Exception('into')); } catch (Exception $e) { echo $e->getMessage(); } unset($e, $g); nl();
  $h = new Hook; echo $h->n; $h->n = 'v'; echo $h->n, json_encode($h->items); nl();
  echo unwindcall(), json_encode(btloop()), incloop($inc), dyn(); nl();
  $fs = [new Fiber('fibloop'), new Fiber('fibloop')]; echo $fs[0]->start(2), $fs[1]->start(1), $fs[0]->resume(), $fs[1]->resume(), $fs[0]->resume(), early([1, 2]); $fs[0]->resume('stop'); $fs[1]->resume(); echo $fs[0]->getReturn(), $fs[1]->getReturn(); nl();
  $fs = [new Fiber(function () { foreach ([new D('fb')] as $d) { Fiber::suspend(1); } })]; $fs[0]->start(); $fs = null; nl();
  echo implode(',', array_map(function ($x) { foreach ([1, 2, 3] as $y) if ($y == $x) return $y * 10; return 0; }, [1, 3, 9])), implode(',', array_filter([1, 2, 3], function ($v, $k) { foreach ([2] as $z) return $v == $z; }, ARRAY_FILTER_USE_BOTH)); nl();
  $x = [3, 1, 2]; usort($x, function ($a, $b) { foreach ([1] as $_) { return $a <=> $b; } }); echo json_encode($x); nl();
  $mat = []; foreach ([1, 2] as $i) foreach ([3, 4] as $j) $mat[$i][$j] = f2($i, $j); echo json_encode($mat); nl();
  echo json_encode([(new A)->iter([1, 3]), (new B)->iter([1])]); nl();
  $cnt = function (array $xs) use (&$cnt) { $n = 0; foreach ($xs as $x) { $n += is_array($x) ? $cnt($x) : 1; } return $n; }; echo $cnt([1, [2, [3, 4]], 5]); nl();
  ['a' => $la, 'b' => [$lb]] = ['a' => 1, 'b' => [2]]; foreach ([[1, [2, 3]], [4, [5, 6]]] as [$p, [$q, $r]]) echo $p, $q, $r; nl();
}
unlink($inc);
function exitloop() { foreach ([new D('x1')] as $d) { foreach ([1] as $y) { exit("bye\n"); } } }
$keep = new D('global'); exitloop();
