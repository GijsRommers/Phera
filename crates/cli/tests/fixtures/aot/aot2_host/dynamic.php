<?php
// Members named at run time, spread arguments, static properties and `clone`.
class Base { 
    protected static array $map = ['a' => ['x' => 1, 'y' => [2, 3]], 'b' => null];
    public static ?string $name = null;
    public int $n = 1; public ?Base $child = null; protected $hidden = 'h'; private $secret = 's';
    private $bag = ['zip' => 'zap'];
    public function __get($k) { return $this->bag[$k] ?? "get($k)"; }
    public function __isset($k) { return isset($this->bag[$k]); }
    public function __call($m, $a) { return "$m(" . implode(',', $a) . ")"; }
    public function add(int $a, int $b = 10, ...$rest) { return $a + $b + count($rest); }
    public function two(int $a, $b = 'def') { return "$a/$b/" . $this->n; }
    protected function prot($x) { return "prot$x"; }
    private function priv() { return 'priv'; }
    public function ref(&$x) { $x++; return $x; }
    public static function stat($x = 's') { return static::class . $x; }
    public function boom($x) { throw new RuntimeException("boom $x"); }
    public function args() { return func_num_args() . json_encode(func_get_args()); }
    public function trace($a = 1, $b = 2) { return (new Exception)->getTrace()[0]['args'] ?? []; }
    public function run(string $m, array $p) { return $this->$m(...$p); }
    public function run1(string $m, $p) { return $this->$m(0 + 1, ...$p); }
    public function plain(string $m, $x) { return $this->{$m}($x); }
    public function none(string $m) { return $this->{$m}(); }
    public function prop(string $k) { return $this->$k; }
    public function has(string $k) { return isset($this->$k) ? 'y' : 'n'; }
    public function both(string $k) { return $this->$k ?? 'dflt'; }
    public static function get(string $k, string $l) { return static::$map[$k][$l] ?? 'none'; }
    public static function deep(string $k, int $i) { return self::$map[$k]['y'][$i]; }
    public static function seen($k) { return isset(static::$map[$k]); }
    public static function put($k, $v) { static::$map[$k]['x'] = $v; }
    public function names() { return [$this::class, static::class, self::class, Missing\Thing::class, Countable::class]; }
    public function copy() { $c = clone $this; $c->n++; return $c; }
    public function __clone() { $this->n += 100; }
}
class Sub extends Base { protected static array $map = ['a' => ['x' => 'sub', 'y' => ['q']]]; protected function prot($x) { return "subprot$x"; } public $hidden = 'hh'; }
class Plain { public $v = [1]; public $o; function dup() { $x = clone $this; $x->v[] = 2; return $x; } }
class Outside { function call(Base $b, string $m, array $a) { return $b->$m(...$a); } function peek($b, $k) { return $b->$k; } }
function attempt(callable $f) { try { $r = $f(); echo json_encode($r), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; } }
$k = 0;
for ($i = 0; $i < 6; $i++) {
    ob_start();
    $o = new Outside;
    foreach ([new Base, new Sub] as $b) {
        attempt(fn() => $b->run('add', [1, 2]));
        attempt(fn() => $b->run('add', [1]));
        attempt(fn() => $b->run('add', [1, 2, 3, 4]));
        attempt(fn() => $b->run('add', []));
        attempt(fn() => $b->run('add', ['5', 2.0]));
        attempt(fn() => $b->run('two', ['b' => 'named', 'a' => 3]));
        attempt(fn() => $b->run('TWO', [7]));
        attempt(fn() => $b->run('prot', ['!']));
        attempt(fn() => $b->run('priv', []));
        attempt(fn() => $b->run('ref', [5]));
        attempt(fn() => $b->run('stat', ['z']));
        attempt(fn() => $b->run('stat', []));
        attempt(fn() => $b->run('boom', ['x']));
        attempt(fn() => $b->run('args', [1, 'two', [3]]));
        attempt(fn() => $b->run('trace', [9]));
        attempt(fn() => $b->run('unknown', [1, 2]));
        attempt(fn() => $b->run1('two', ['tail']));
        attempt(fn() => $b->run1('two', null));
        attempt(fn() => $b->run1('args', new ArrayIterator([1, 2])));
        attempt(fn() => $b->plain('two', 4));
        attempt(fn() => $b->plain('nope', 4));
        attempt(fn() => $b->plain('boom', 4));
        attempt(fn() => $b->none('priv'));
        attempt(fn() => $b->none('add'));
        foreach (['n', 'hidden', 'secret', 'zip', 'zop', 'child'] as $p) { attempt(fn() => [$b->prop($p), $b->has($p), $b->both($p), $o->peek($b, $p)]); }
        attempt(fn() => [$b::get('a', 'x'), $b::get('b', 'x'), $b::get('c', 'x'), $b::seen('a'), $b::seen('zz')]);
        attempt(fn() => $b::deep('a', 0));
        attempt(fn() => $b->names());
        attempt(fn() => [$b->copy()->n, $b->n, $b->copy()->copy()->n]);
        attempt(fn() => $o->call($b, 'prot', [1]));
        attempt(fn() => $o->call($b, 'two', [1, 2]));
        $b::put('k' . ($i % 3), $i);
    }
    $p = new Plain; $p->o = $p; $q = $p->dup();
    echo json_encode([$p->v, $q->v, $q->o === $p]), "\n";
    $d = new DateTime('2024-01-02'); $e = clone $d; $e->modify('+1 day'); echo $d->format('c'), $e->format('c'), "\n";
    $out = ob_get_clean();
    if ($i == 0 || $i == 5) echo $out;
    $k += strlen($out);
}
echo $k, "\n";
class NoMagic { public $a = 1; function go(string $m, array $p = []) { return $this->$m(...$p); } function p($n) { return $this->$n; } function go0($m) { return $this->$m(); } }
for ($i = 0; $i < 3; $i++) { $n = new NoMagic; attempt(fn() => $n->go('zilch')); attempt(fn() => $n->go0('zilch')); attempt(fn() => $n->go0('')); attempt(fn() => $n->p('a')); attempt(fn() => $n->p('zz')); }
