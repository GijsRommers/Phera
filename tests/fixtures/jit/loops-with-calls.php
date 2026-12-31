<?php
// Loops that call functions, left at each kind of place. `crates/cli/tests/jit.rs`
// compares the output with PHP.
class Acc {
    public int $n = 0; public float $f = 0.5; protected $any = null; private int $limit = 1000;
    public ?int $last = null; public bool $on = false;
    public static int $made = 0;
    function add(int $d, int $times = 1): int { $this->n += $d * $times; return $this->n; }
    function get(): int { return $this->n; }
    function wrap(): int { if ($this->n > $this->limit) { $this->n = 0; $this->on = !$this->on; } return $this->twice($this->n); }
    private function twice(int $v): int { return $v * 2; }
    function scale(float $by): float { $this->f = $this->f * $by; if ($this->f > 1000.0) $this->f = 1.0; return $this->f; }
    function touch(): void { $this->n++; --$this->n; ++$this->n; $this->last = $this->n; }
    function maybe($v) { return $v > 5 ? $v : null; }
    function untyped($v) { $this->any = $v; return $this->any; }
    function peer(Acc $o): int { return $o->n; }
    function big(int $v): int { return $v + PHP_INT_MAX - 100; }
    function late(int $i, int $at): int { if ($i === $at) { return $this->n . 'x'; } return $i; }
    function boom(int $i, int $at): int { $this->n = $i; if ($i === $at) throw new RangeException("at $i"); return $i; }
    function warn(int $i, int $at): int { $this->n += 1; if ($i === $at) { return $undefined ?? $this->nope; } return $i; }
    static function mask(int $a): int { return self::low($a) + 1; }
    static function low(int $a): int { return $a & 255; }
}
class Ends { function __destruct() { echo "gone\n"; } }
class Sub extends Acc { function get(): int { return parent::get() + 1; } }
function plus($a, $b) { return $a + $b; }
function twiceplus($a, $b = 3) { return plus($a, $b) + plus($b, $a); }

function basics(Acc $p, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $p->add($i) + $p->get(); $p->touch(); $s += $p->wrap(); $s %= 100003; }
    return [$s, $p->n, $p->last, $p->on];
}
function floats(Acc $p, int $n) {
    $s = 0.0;
    for ($i = 0; $i < $n; $i++) { $s += $p->scale(1.25) - $p->scale(1); $s = $s * 0.5; }
    return [$s, $p->f];
}
function aliases(Acc $p, Acc $q, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $p->n = $i; $s += $q->add(2) + $p->get(); $q->n = 7; $s += $p->n; }
    return [$s, $p->n, $q->n, $p === $q];
}
function peers(Acc $p, Acc $q, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $q->add($i); $s += $p->n - $p->peer($q); }
    return [$s, $p->n, $q->n];
}
// The variables change hands, the object that `$old` held stays or goes.
function hands(Acc $p, Acc $q, int $n) {
    $s = 0; $old = new Ends; $h = $q;
    for ($i = 0; $i < $n; $i++) { $h->add(1); $h = $p; $h->n += 2; $s += $p->get(); $old = $h; $same = $old === $p; }
    return [$s, $p->n, $q->n, $same, $h === $q];
}
// Another object, or none, is in the variable when the next round begins.
function swapped(Acc $a, Acc $b, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s = ($s * 3 + $a->get()) % 10007; $t = $a; $a = $b; $b = $t; }
    return [$s, $a->n, $b->n];
}
function moved(Acc $a, Acc $b, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $a->get(); $a = $b; }
    return [$s, $a === $b];
}
function rotated(Acc $a, Acc $b, Acc $c, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s = ($s * 3 + $a->add(1)) % 10007; $a->n += 2; $t = $a; $a = $b; $b = $c; $c = $t; }
    return [$s, $a->n, $b->n, $c->n];
}
function sometimes(Acc $a, Acc $b, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s = ($s * 3 + $a->add(1)) % 10007; if ($i % 90 === 89) { $t = $a; $a = $b; $b = $t; $a->n += 5; } }
    return [$s, $a->n, $b->n];
}
function restarts(Acc $a, Acc $b, int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s = ($s * 3 + $a->add(1)) % 10007; if ($i % 90 !== 89) continue; $t = $a; $a = $b; $b = $t; }
    return [$s, $a->n, $b->n];
}
function drops(Acc $b, int $n, int $at) {
    $s = 0; $a = $b;
    for ($i = 0; $i < $n; $i++) { if ($a) $s += $a->get(); $s += $b->get(); if ($i === $at) $a = null; }
    return [$s, $a];
}
function dropped(Acc $b, int $n) {
    $s = 0; $a = $b;
    for ($i = 0; $i < $n; $i++) { if ($a) $s += $a->get() + 1; $a = null; $s += $b->get(); }
    return [$s, $a];
}
function statics(int $n) {
    $s = 0; $i = 0;
    while ($i < $n) { $s = plus($s, Acc::mask($i)); $s += twiceplus($i) - twiceplus($i, 1); ++$i; if ($i % 3 === 0) continue; $s -= Acc::low($s); }
    return $s;
}
function breaks(Acc $p, int $n, int $at) {
    $r = -1;
    for ($i = 0; $i < $n; $i++) { $p->add(1); if ($p->get() === $at) { $r = $i; break; } $p->add(1); }
    return [$r, $i, $p->n];
}
function overflows(Acc $p, int $n, int $near) {
    $s = 0; $kinds = 0;
    for ($i = 0; $i < $n; $i++) { $p->add(1); try_none(); $x = plus($i, $near); $kinds += (int) is_float($x); }
    return [$x, $kinds, $p->n];
}
function try_none() { return 1; }
function typeerror(Acc $p, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $p->add(1); $s += $p->late($i, $at); $p->add(1); }
    return $s;
}
function throws(Acc $p, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $p->get(); $s += $p->boom($i, $at); }
    return $s;
}
function warns(Acc $p, int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $p->get(); $s += $p->warn($i, $at); }
    return $s;
}
function nulls(Acc $p, int $n) {
    $c = 0; $v = 0;
    for ($i = 0; $i < $n; $i++) { $v = $p->maybe($i % 11); if ($v === null) $c++; else $c += $v; $p->untyped($i); $w = $p->untyped(null); $c += $w ?? 2; }
    return [$c, $v, $w];
}
function kinds(Acc $p, int $n, $s) {
    for ($i = 0; $i < $n; $i++) { $s = plus($s, $p->get()); $s += $p->maybe(9); }
    return $s;
}
function objects(Acc $p, int $n) {
    for ($i = 0; $i < $n; $i++) { $x = $p->untyped($i); $o = plus($x, 1); $h = $p; $p->add(1); $o += $h->get(); $same = $h === $p; }
    return [$x, $o, $h === $p, $same, $h->n];
}
function maxed(Acc $p, int $n) { $p->n = PHP_INT_MAX - $n + 30; for ($i = 0; $i < $n; $i++) { $p->add(1); $p->get(); } return $p->n; }
// Calls that do more than run the instructions of the function.
#[Deprecated] function old($v) { return $v + 1; }
#[NoDiscard] function needed($v) { return $v + 1; }
function counted() { static $n = 0; return ++$n; }
function passed() { return func_num_args() + array_sum(func_get_args()); }
const STEP = 3;
function stepped($v, $by = STEP * 2) { return $v + $by; }
function grows(&$v) { $v++; return $v; }
function spread(...$all) { return count($all); }
function rounded(float $v = 1): float { return $v; }
class Late {
    public static function make() { return static::VALUE + static::extra(); }
    public static function extra() { return 1; }
    const VALUE = 10;
}
class Later extends Late { const VALUE = 20; public static function extra() { return 2; } }
function more_than_a_call(int $n) {
    $s = 0; $r = 0;
    for ($i = 0; $i < $n; $i++) {
        $s += counted() + passed($i, 2) + stepped($i) + stepped($i, 1) + grows($r) + spread(1, $i);
        $s += Late::make() + Later::make();
        if ($i === $n - 2) { $s += old($i); needed($i); }
    }
    return [$s, $r];
}
function defaults(int $n) {
    for ($i = 0; $i < $n; $i++) { $a = rounded(); $b = rounded($i); }
    return [var_export($a, true), var_export($b, true)];
}
function ids(Acc $p, int $n) {
    for ($i = 0; $i < $n; $i++) { $p->add(1); $p->get(); }
    $copy = clone $p; $p->add(1);
    return [$copy == $p, $copy->n, $p->n, spl_object_id($copy) - spl_object_id(new Acc)];
}
function show($name, $f) {
    try { $r = $f(); } catch (Throwable $e) { $r = [get_class($e), $e->getMessage(), $e->getLine(), str_replace(__FILE__, 'FILE', $e->getTraceAsString())]; }
    echo $name, ' ', json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n";
}
set_error_handler(function ($no, $msg, $file, $line) { echo "[$msg @$line", str_contains($msg, "unction ") ? "" : " " . count(debug_backtrace()), "]\n"; return true; });
foreach ([200, 300, 301, 1000, 1001, 40000] as $n) {
    show('basics', fn() => basics(new Acc, $n));
    show('basics sub', fn() => basics(new Sub, $n));
    show('floats', fn() => floats(new Acc, $n));
    $p = new Acc; show('aliases same', fn() => aliases($p, $p, $n));
    show('aliases other', fn() => aliases(new Acc, new Sub, $n));
    show('peers', fn() => peers(new Acc, new Sub, $n));
    $p = new Acc; show('hands same', fn() => hands($p, $p, $n));
    show('hands other', fn() => hands(new Acc, new Sub, $n));
    // Something else holds the objects too.
    [$x, $y, $z] = [new Acc, new Sub, new Acc]; $x->n = 1; $y->n = 1000; $z->n = 77;
    show('swapped', fn() => swapped($x, $y, $n)); show('swapped odd', fn() => swapped($x, $y, $n + 1));
    show('moved', fn() => moved($x, $y, $n)); show('moved same', fn() => moved($x, $x, $n));
    show('rotated', fn() => rotated($x, $y, $z, $n)); show('sometimes', fn() => sometimes($x, $y, $n));
    show('restarts', fn() => restarts($x, $y, $n)); show('dropped', fn() => dropped($x, $n));
    show('drops', fn() => drops($x, $n, $n - 9)); show('all', fn() => [$x->n, $y->n, $z->n]);
    show('statics', fn() => statics($n));
    show('breaks', fn() => breaks(new Acc, $n, $n - 3));
    show('overflows', fn() => overflows(new Acc, $n, PHP_INT_MAX - 100));
    $p = new Acc; show('typeerror', fn() => typeerror($p, $n, $n - 9)); echo $p->n, "\n";
    $p = new Acc; show('throws', fn() => throws($p, $n, $n - 9)); echo $p->n, "\n";
    $p = new Acc; show('warns', fn() => warns($p, $n, $n - 9)); echo $p->n, "\n";
    show('nulls', fn() => nulls(new Acc, $n));
    show('kinds int', fn() => kinds(new Acc, $n, 1));
    show('kinds float', fn() => kinds(new Acc, $n, 1.5));
    show('more than a call', fn() => more_than_a_call($n));
    show('defaults', fn() => defaults($n));
    show('ids', fn() => ids(new Acc, $n));
    show('objects', fn() => objects(new Acc, $n));
    $p = new Acc; show('maxed', fn() => maxed($p, $n)); echo $p->n, "\n";
}
