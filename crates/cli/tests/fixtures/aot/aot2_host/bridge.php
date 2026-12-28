<?php
// Instructions that compiled bodies hand to the interpreter in their frame.
class Magic {
    private array $data = ['year' => 2026, 'name' => 'x'];
    public int $gets = 0;
    public ?object $child = null;
    public function __get($n) { $this->gets++; if ($n === 'boom') throw new DomainException("no $n"); return $this->data[$n] ?? null; }
    public function __isset($n) { return isset($this->data[$n]); }
    public function __set($n, $v) { $this->data[$n] = $v; }
    public function __unset($n) { unset($this->data[$n]); }
    public function __clone() { $this->data['cloned'] = true; }
    public function add(int $a, int $b = 10, int ...$rest) { return $a + $b + array_sum($rest) + $this->year; }
    public static function make(string $s = 'd', int $n = 1) { return static::class . ":$s:$n"; }
    public function own(string $k) { return $this->$k . '/' . $this->year; }
    public function run(array $seq) {
        $out = '';
        foreach ($seq as [$m, $args]) { $out .= $this->{$m}(...$args) . ','; }
        return $out;
    }
}
class Kid extends Magic { public static function make(string $s = 'k', int $n = 7) { return 'kid ' . parent::make($s, $n); } }
class Reg {
    public static array $items = ['a' => [1, 2], 'b' => []];
    public static int $hits = 0;
    const NAMES = ['one' => 1, 'two' => 2];
    public static function get(string $k) { static::$hits++; return static::$items[$k][0] ?? 'none'; }
    public static function push(string $k, $v) { static::$items[$k][] = $v; return count(static::$items[$k]); }
    public static function drop(string $k) { unset(static::$items[$k]); return isset(self::$items[$k]); }
}
class D { public function __construct(public string $n) {} public function __destruct() { echo "~{$this->n} "; } }
function dyn(object $o, string $m, array $args) { $r = $o->$m(...$args); return "$m=$r"; }
function named(Magic $o, int $x) { return $o->add(b: $x, a: $x * 2); }
function statics(string $c, string $m, $v) { return $c::$m($v) . '|' . $c::$m(); }
function props(object $o, string $p) { $a = $o->year; $b = $o->$p; $o->$p = 'set' . $a; $c = $o->$p; unset($o->$p); return [$a, $b, $c, isset($o->$p), $o->$p ?? 'gone', $o->name ?? 'noname']; }
function thrower(object $o, int $n) {
    $log = [];
    try { $log[] = $o->year; if ($n % 2) { $log[] = $o->boom; } $log[] = 'fine'; }
    catch (DomainException $e) { $log[] = $e->getMessage() . '@' . count($e->getTrace()) . ':' . $e->getTrace()[0]['function']; }
    $m = $n % 3 === 0 ? 'missing' : 'own';
    try { $log[] = $o->$m(...['name']); } catch (Error $e) { $log[] = get_class($e) . ':' . $e->getMessage(); }
    finally { $log[] = 'fin'; }
    return implode(';', $log);
}
function clones(Magic $o) { $c = clone $o; return $c->cloned . '-' . ($o->cloned ?? 'orig'); }
function closures(int $x, array $list) {
    $y = $x * 2; $f = function ($v) use ($x, $y) { return $v + $x + $y; };
    $g = fn ($v) => $v * $y;
    $sum = 0; $h = function ($v) use (&$sum) { $sum += $v; };
    foreach ($list as $v) { $h($f($v) + $g($v)); }
    return $sum;
}
function natives(array $a, string $s) {
    $it = new ArrayIterator($a); $r = [];
    foreach ($it as $k => $v) { $r[] = "$k=$v"; }
    $n = preg_replace('/o/', '0', $s); $c = 0; $t = str_replace('l', 'L', $s, $c);
    $d = new DateTimeZone('UTC'); preg_match('/(l+)/', $s, $m); sort($a);
    return [$r, $n, $t, $c, $d->getName(), $m[1] ?? null, $a, array_map(fn ($v) => $v . $s, $a), [...$a, ...[9, 8]]];
}
function warns(array $a, $o) { $x = $a['nope']; $y = $undef ?? 'q'; $z = $o->nothing; return [$x, $y, $z, "$a[0]"]; }
function destr(int $n) { $d = new D("d$n"); $m = 'strtoupper'; $q = $m($d->n); $d = new D("e$n"); $e = clone $d; $e->n = "c$n"; return $q . $e->n; }
function constant_names(string $c) { return [$c::NAMES['two'], Reg::class, (new $c)::class]; }
function autoloads(string $c, int $n) { $o = new $c(...[$n]); return $o->v . $c::K . (new AutoA($n))->v; }
function keep_ref(array $in) { $a = $in; $b = &$a['k']; $b = 5; $c = $a; $b = 6; return [$a, $c, array_sum($a)]; }
function by_name(string $f, array $args) { return $f(...$args); }
function swap(&$a, &$b) { [$a, $b] = [$b, $a]; return 'ok'; }
function refs(string $f, int $n) { $x = $n; $y = "s$n"; $r = $f(...[&$x, &$y]); $z = $f($x, $y); return [$x, $y, $r, $z]; }
function nested(Magic $o, array $l) { return strlen($o->{'own'}(...['name'])) + max($o->add(...$l), count([...$l, $o->year])); }
set_error_handler(function ($no, $msg) { echo "[w:$msg] "; return true; });
spl_autoload_register(function ($c) {
    echo "(load $c) ";
    if (str_starts_with($c, 'Auto')) {
        eval("class $c { const K = 'k$c'; public function __construct(public int \$v) {} }");
    }
});
for ($i = 0; $i < 4; $i++) {
    $m = new Magic; $k = new Kid;
    echo dyn($m, 'add', [1, 2, 3, $i]), ' ', dyn($k, 'own', ['name']), ' ', named($m, $i), "\n";
    echo $m->run([['add', [1]], ['own', ['name']], ['add', ['b' => 5, 'a' => $i]]]), "\n";
    echo statics('Magic', 'make', "v$i"), ' ', statics('Kid', 'make', "v$i"), "\n";
    echo json_encode(props(new Magic, 'p')), json_encode(props(new Kid, 'name')), $m->gets, "\n";
    echo thrower($m, $i), ' ', clones($k), ' ', closures($i, [1, 2, 3]), "\n";
    echo Reg::get('a'), Reg::get('b'), Reg::get('zz'), Reg::push('b', $i), Reg::push("n$i", 1), var_export(Reg::drop("n$i"), true), Reg::$hits, "\n";
    echo json_encode(natives([3, 1, 2], "hello$i world")), "\n";
    echo json_encode(warns(['z'], new stdClass)), "\n";
    echo destr($i), "\n";
    echo json_encode(constant_names('Reg')), "\n";
    echo autoloads($i < 2 ? 'AutoB' : 'AutoC', $i), "\n";
    echo json_encode(keep_ref(['j' => $i])), ' ', json_encode(refs('swap', $i)), ' ', by_name('max', [1, $i, 2]), ' ', nested($m, [1, 2, $i]), "\n";
    try { echo autoloads('Nope', 1); } catch (Error $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n"; }
    try { echo by_name('intdiv', [1, 0]); } catch (Error $e) { echo $e->getMessage(), ' ', $e->getTraceAsString(), "\n"; }
}

// Registers that never hold anything.
function unpacks_nothing() {
  [$a, $b] = [$never, $set];
  return [$a, $b];
}
function prints_nothing($given) { echo $never; return $given; }
set_error_handler(function ($no, $message) { echo $message, "\n"; return true; });
var_dump(unpacks_nothing(), prints_nothing('given'));
restore_error_handler();

// Its name contains the path of the file, which is another one in the build.
$anonymous = new class(3) {
  const K = 11;
  function __construct(public int $n) {}
  function constant() { return self::K + $this->n; }
  function same() { return new self($this->n + 1); }
};
var_dump($anonymous->constant(), $anonymous->same()->constant());

// Native code calls bodies with loops: the interpreter runs those, and stays
// with it when Tier 2 cannot.
class Rows implements Iterator {
  private int $at = 0;
  function rewind(): void { echo "rewind\n"; $this->at = 0; }
  function valid(): bool { return $this->at < 5; }
  function current(): mixed { return $this->at * 10; }
  function key(): mixed { return 'r' . $this->at; }
  function next(): void { echo "next {$this->at}\n"; ++$this->at; }
}
class SeekableRows extends Rows implements SeekableIterator {
  function seek(int $offset): void {
    self::rewind();
    for ($i = 0; $i < $offset; ++$i) self::next();
  }
}
function digits($a, $b) {
  $sum = 0;
  for ($i = 0; $i < 20; $i++) { $sum += $a % ($i + 2) - $b % ($i + 2); }
  return $sum;
}
foreach (new LimitIterator(new SeekableRows, 2, 2) as $key => $value) { echo "$key=$value\n"; }
$numbers = [17, 4, 23, 8, 15, 42, 16];
usort($numbers, 'digits');
echo implode(' ', $numbers), ' ', implode(' ', array_map('digits', $numbers, [1, 2, 3, 4, 5, 6, 7])), "\n";
