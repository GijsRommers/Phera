<?php
// Arguments of every simple kind, sent to callees of every simple kind. No
// object here has a destructor, so the loop that enters calls directly runs.
set_error_handler(function ($no, $str) { echo "[$str]"; return true; });
function nl() { echo "\n"; }
function t2($a, $b) { return json_encode([$a, $b]); }
function t3($a, $b, $c = 'C') { $x = func_num_args(); return json_encode([$a, $b, $c, $x]); }
function ti(int $a, float $b, ?string $c = null, int|string $d = 4) { return var_export($a, true) . var_export($b, true) . var_export($c, true) . var_export($d, true); }
function many($a, $b, $c, $d, $e, $f, $g) { $s = ''; foreach (func_get_args() as $q) $s .= json_encode($q); return $s; }
function toomany($a) { return count(func_get_args()) . json_encode($a); }
function byref(&$a, $b) { $a .= $b; return $a; }
function obj(Countable $c, ?ArrayAccess $a = null, int|iterable $x = []) { return count($c) . ($a ? 'A' : 'n'); }
function idp($x) { return $x; } function add1($x) { return $x + 1; } function addb($x, $y) { return $x + $y; } function adds(int $x): string { return $x . 's'; }
function ret(object $o): object { return $o; }
function mut(array $a) { $a[] = 'm'; return $a; }
class Base { public array $items = ['k' => 'kv', 3 => [1, 2]]; public $n = 5; protected ?Base $next = null; public static $st = ['s' => 'sv']; const K = 'key';
  public function __construct(int $n = 1, ?Base $next = null, public string $tag = 'tag') { $this->n = $n; $this->next = $next; }
  public function get(string $cls, $d = null, ...$more) { return $cls . json_encode($d) . count($more); }
  public function names() { return $this->get(static::class) . $this->get(self::class, 1) . $this->get(Base::class, static::class) . $this->get(Nope\Missing::class, 1, 2); }
  public function chain(): static { return $this; } public function nxt(): ?Base { return $this->next; } public function me(): self { return $this; } public function bad(): Countable { return $this; } public function it(): iterable|Base { return $this; }
  public function path($i) { return t3($this->items['k'], $this->items[$i][1], $this->n) . t2($this->items[$i], self::$st['s']) . t2($this->next?->n, $this->tag[0]); }
  public static function make(...$a): static { return new static(...$a); } public static function sum($a, $b = 2) { return static::class . ($a + $b); }
  public function rec(int $n, array $acc = []) { return $n === 0 ? count($acc) : $this->rec($n - 1, [...$acc, $n]); } }
class Kid extends Base { public function names() { return parent::names() . $this->get(parent::class, 7); } public static function sum($a, $b = 3) { return 'K' . parent::sum($a, $b); } }
class Box extends ArrayObject { public function offsetGet(mixed $key): mixed { return parent::offsetGet($key); } public function offsetExists(mixed $key): bool { return parent::offsetExists($key); } public function count(): int { return parent::count(); } }
class Col implements ArrayAccess, Countable, IteratorAggregate { public function __construct(protected array $i = []) {} public function offsetGet($k): mixed { return $this->i[$k]; } public function offsetSet($k, $v): void { if ($k === null) $this->i[] = $v; else $this->i[$k] = $v; } public function offsetExists($k): bool { return isset($this->i[$k]); } public function offsetUnset($k): void { unset($this->i[$k]); } public function count(): int { return count($this->i); } public function getIterator(): Iterator { return new ArrayIterator($this->i); } }
class Mg { private $d = ['a' => 1]; public function __get($n) { return $this->find($n, 10, static::class); } public function __isset($n) { return isset($this->d[$n]); } public function __set($n, $v) { $this->d[$n] = $v; } private function find($n, $x, $c) { return $this->d[$n] ?? "$c$n$x"; } public function __clone() { $this->d['c'] = 1; } }
class Str1 { public function __construct(public $v = 's') {} public function __toString(): string { return "S{$this->v}"; } }
function run($rows, $i, $u = null) {
  $a = 1; $ref = 7; $alias = &$ref; $arr = ['x' => 'ax', 'y' => ['z' => 'az'], 5 => 'five'];
  echo t2(1, 1), t2(2, $a), t2($a, $a), t2(1.5, null), t2(true, false), t2('s', "d$a"), t3(1, 2), t3(null, null, null); nl();
  echo t2($rows[0], $rows[1]), t2($rows[$i], $rows[$i + 1]), t2($arr['x'], $arr['y']['z']), t2($arr['nope'], 1), t2(1, $arr['nope']), t2($arr['nope'] ?? 'dq', $a), t2($undef, $a), t2($a, $undef2), t2($undef3, $undef4); nl();
  echo t2($ref, $alias), t2($alias, 1), t2($a, $a = 5), t2($a, $a++), t2($a++, $a), t2(++$a, $a), t2($a, $a += 2), t2($b = 3, $b), t2($b, $b = 4), $a, $b; nl();
  echo ti(1, 2), ti('3', '4.5'), ti(1, 2.5, 'x'), ti(1, 2, 5), ti(true, 1), ti(1, 1, null, 'q'), ti(1, 2, new Str1); nl();
  foreach ([['x', 1], [1, 'y'], [1, 2, []], [null, 1], [1.5, 2]] as $bad) try { echo ti(...$bad); } catch (TypeError $e) { echo substr($e->getMessage(), 0, strpos($e->getMessage(), ', called') ?: 200), ' '; } nl();
  try { echo ti(1, 'abc'); } catch (TypeError $e) { echo substr($e->getMessage(), 0, 54); } try { echo ti($rows[0], $u); } catch (TypeError $e) { echo substr($e->getMessage(), 0, 54); } nl();
  echo many(1, 2, 3, 4, 5, 6, 7), many('a', $a, $arr['x'], Base::class, null, 1.5, true), toomany(1), toomany(1, 2, 3), toomany($rows); nl();
  $s = 'q'; echo byref($s, 'w'), byref($s, $s), $s, byref($arr['x'], 1), $arr['x'], byref($arr['new'], 2), json_encode($arr); nl();
  echo obj(new Col([1])), obj(new Box([1, 2]), new Box), obj(new ArrayObject, null, [1]); try { obj(new Mg); } catch (TypeError $e) { echo substr($e->getMessage(), 0, 70); } nl();
  echo idp(1), idp($arr['x']), add1(1), add1(PHP_INT_MAX), add1('5'), addb(1, 2), addb(1, 2.5), addb('3', 4), adds(5), adds('6'), idp($undefz) ?? 'nul'; nl();
  try { addb([], 1); } catch (TypeError $e) { echo $e->getMessage(); } try { add1([1]); } catch (TypeError $e) { echo $e->getMessage(), $e->getLine(); } nl();
  $b = new Base; $k = new Kid(2, $b, 'kt'); $k2 = new Kid(3, new Base(4)); echo $b->names(), $k->names(), $k->path(3), $k2->path(3); nl();
  echo $k->chain()->me()->nxt()->n, $k->it()->n, $b->nxt() === null ? 'N' : 'x', ret($k)->tag, $k->rec(5); try { $k->bad(); } catch (TypeError $e) { echo $e->getMessage(); } nl();
  echo Kid::make(8)->n, Base::make(n: 9)->n, Kid::sum(1), Base::sum(1), Kid::sum(1, 1), get_class(Kid::make()), (new Kid)->n, (new Base('12'))->n; try { new Base('zz'); } catch (TypeError $e) { echo substr($e->getMessage(), 0, 70); } nl();
  $box = new Box(['p' => 1, 2 => 'two', 'n' => null]); echo $box['p'], $box[2], $box['2'], json_encode(isset($box['p'])), json_encode(isset($box['zz'])), json_encode(isset($box['n'])), $box->offsetGet('p'), json_encode($box->offsetExists('n')), json_encode($box['missing']), count($box), $box->offsetGet(key: 'p'); nl();
  try { $box->offsetGet(); } catch (ArgumentCountError $e) { echo preg_replace('/ in .* on line/', '', $e->getMessage()); } echo json_encode($box->offsetGet(2.0)), json_encode($box->offsetGet(true)); nl();
  $c = new Col(['a' => 1, 'b' => ['c' => 2]]); $c[] = 5; $c['z'] = 6; unset($c['a']); echo $c['b']['c'], json_encode(isset($c['b'])), json_encode(empty($c['q'])), $c['q'] ?? 'dflt', count($c), t2($c['z'], $c['b']), json_encode(iterator_to_array($c)); nl();
  $m = new Mg; $m->b = 2; $m2 = clone $m; echo $m->a, $m->b, $m->zed, json_encode(isset($m->a)), json_encode(isset($m->no)), $m->no ?? 'df', json_encode(empty($m->a)), $m2->c, t2($m->a, $m2->c), $m->c; nl();
  $z = [1, 2]; echo json_encode(mut($z)), json_encode($z), json_encode(mut(mut($z))), t2($z, $z[] = 3), json_encode($z); nl();
  $o = new stdClass; $o->p = ['q' => new Base(6)]; $o->{'1'} = 'one'; echo t2($o->p['q']->n, $o->{'1'}), t2($o->p['q']->items['k'], $o->none), t2($o, null); nl();
  $f = fn($p, $q = 'Q') => "$p$q$a"; echo $f(1), $f($a, $arr['x']), $f($f(1), $f(2, 3)), $f(...[1]), $f(q: 1, p: 2); nl();
  $big = []; for ($j = 0; $j < 3; $j++) { $big[] = t2($j, $big[$j - 1] ?? null); $big[] = t3($big[$j], $j, count($big)); } echo json_encode($big); nl();
  echo t2(PHP_VERSION_ID > 80000, __LINE__), t2(Base::K, Kid::$st['s']), t2(-1, -$a), t2(!$a, (string) $a), t2([1, $a], ['k' => $arr['x']]), t2($a ?: 1, $u ?? 'unull'); nl();
}
for ($r = 0; $r < 4; $r++) { echo "== $r\n"; run([10, 'r1', [3]], $r % 3); }
function deep($n) { return $n ? deep($n - 1) + 1 : 0; } echo deep(20000), "\n";
function gg(int $n, string $c, $z = 1) { foreach ([1, 2] as $x) { $g = yield t3($x, $n, $c); if ($g) echo t2($g, $z); } return $c; }
$g = gg(3, Base::class); foreach ($g as $v) echo $v; echo $g->getReturn(); $g = gg(4, 'x', 2); $g->current(); echo $g->send('sent'), "\n";
$bt = function ($a, $b) { return (new Exception)->getTraceAsString(); }; function trace($x, $y = 2) { return debug_backtrace()[0]['args']; } echo json_encode([trace(1), trace(1, $bt === null), trace('a', 'b')]), "\n";
for ($i = 0; $i < 70; $i++) ${"v$i"} = $i;
eval('function wide() { ' . implode('', array_map(fn($i) => "\$v$i = $i;", range(0, 54))) . ' return t2($v70, 6) . t2(6, $v70) . t2($v6, $v70) . t2($v70 . "a", $v6) . t3([$v1][0], [$v70][0], 3); }'); echo wide(), wide(), "\n";
