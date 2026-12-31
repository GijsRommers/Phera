<?php
// Loops that make objects, left at each kind of place. `crates/cli/tests/jit.rs`
// compares the output with PHP. The numbers of objects are part of it: each
// test ends with those of the next new ones.
class Plain { public $a = 1; public $b = 2.5; public ?int $c = null; function sum() { return $this->a + $this->b; } }
class Vec {
    function __construct(public float $x, public float $y = 2) {}
    function scale(float $by): static { return new static($this->x * $by, $this->y * $by); }
    function plus(Vec $o): self { return new self($this->x + $o->x, $this->y + $o->y); }
    function len2(): float { return $this->x * $this->x + $this->y * $this->y; }
    function me(): static { return $this; }
    static function of(int $x): Vec { return new Vec($x, 1); }
}
class Vec3 extends Vec { public array $tags = ['a', 'b']; public string $name = 'three'; }
final class Fixed {
    private function __construct(public readonly int $v, protected readonly ?int $w) {}
    static function of(int $v): self { return new self($v, null); }
    function next(): self { return new self($this->v + 1, $this->v); }
    function spoil(): void { $this->v = 1; }
}
class Late {
    public int $n; public ?int $m;
    function __construct(int $n, int $at) { if ($n !== $at) $this->n = $n; }
    function get(): int { return $this->n; }
}
class Picky {
    public static int $made = 0; public int $n = 0;
    function __construct(int $n, int $at) { $this->n = $n; if ($n === $at) throw new RangeException("no $n"); $this->n++; }
}
class Untyped { public $v; function __construct($v) { $this->v = $v; } }
class Holds { public int $v = 0; function __construct(int $v) { $t = new Untyped($v); $u = new Untyped(1); $this->v = $t->v + $u->v; } }
class Loud { function __construct(public int $n) {} function __destruct() { echo "~{$this->n} "; } }
class T {}
class Own { public $n = 1; function two() { $z = new Own; $y = new Own; return $z->n + $y->n; } }

function two(int $a) { $v = new Vec($a, 1); $w = new Vec($a, 2); return $w; }
function first(int $a) { $v = new Vec($a, 1); $w = new Vec($a, 2); return $v; }
function swapped(Vec $p, Vec $q) { $x = $p->x; $p = new Vec($q->x, $x); return $p->y; }

function plain(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $p = new Plain; $p->a = $i; $p->c = $i; $s += $p->sum() + $p->c; }
    return [$s, $p];
}
function vectors(int $n) {
    $s = 0.0;
    for ($i = 0; $i < $n; $i++) { $v = new Vec($i % 10, $i % 7); $s += $v->scale(2)->len2(); }
    return [$s, $v];
}
// The object of one round is used in the next one.
function chained(int $n) {
    $v = new Vec(1, 2);
    for ($i = 0; $i < $n; $i++) { $v = $v->plus(new Vec($i % 3))->scale(0.5); $v->x += 1; }
    return $v;
}
function hands(int $n) {
    $a = new Vec(1); $b = new Vec(2); $c = $a; $s = 0;
    for ($i = 0; $i < $n; $i++) { $t = $a; $a = $b; $b = $t; $c = $a->me(); $b->y = $i; if ($i % 4 === 1) $b = new Vec($i % 5); if ($c === $a) $s++; if ($c !== $b) $s++; }
    return [$s, $a, $b, $c, $c === $a];
}
function static_new(int $n) {
    $v = new Vec3(1, 1); $s = 0;
    for ($i = 0; $i < $n; $i++) { $v = $v->scale(1.0); $w = Vec::of($i % 6); $s += $w->x + $v->y; }
    return [$s, $v, $w];
}
function readonly_new(int $n) {
    $f = Fixed::of(0);
    for ($i = 0; $i < $n; $i++) { $f = $f->next(); $g = Fixed::of($f->v); }
    try { $g->spoil(); } catch (Error $e) { echo $e->getMessage(), "\n"; unset($e); }
    return [$f, $g];
}
function discarded(int $n) {
    $s = 0; $a = new T; $b = new T; $c = new T; unset($b, $a, $c);
    for ($i = 0; $i < $n; $i++) { new Vec($i); new Holds($i); $s += (new Holds($i))->v; $h = new Holds($i); }
    return [$s, $h];
}
// The variables of a function go in their order: each round swaps two ids.
function pairs(int $n) {
    $w = new Own; $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $w->two(); }
    return [$s, $w];
}
function locals(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $v = two($i % 9); $w = first($i % 8); $s += swapped($v, $w) + swapped($w, new Vec(3)); }
    return [$s, $v, $w];
}
// The new object is there and the old one still is when the loop is left.
function halfway(int $n, int $at) {
    $p = new Picky(1, 0); $q = $p; $s = 0;
    try {
        for ($i = 2; $i < $n; $i++) { $q = $p; $p = new Picky($i, $at); $s += $p->n; }
    } catch (RangeException $e) { echo $e->getMessage(), ' ', $e->getLine(), ' ', $e->getTraceAsString(), "\n"; unset($e); }
    return [$s, $p, $q];
}
function missing(int $n, int $at) {
    $s = 0; $l = null;
    try {
        for ($i = 0; $i < $n; $i++) { $l = new Late($i, $at); $s += $l->get(); }
    } catch (Error $e) { echo $e->getMessage(), "\n"; unset($e); }
    return [$s, isset($l->n), isset($l->m), $l];
}
function converts(int $n, int $at) {
    $s = 0;
    try {
        for ($i = 0; $i < $n; $i++) { $v = new Vec($i === $at ? '1.5' : $i); $s += $v->x; if ($i === $at + 9) $v = new Vec('x'); }
    } catch (TypeError $e) { echo $e->getMessage(), "\n"; unset($e); }
    return [$s, $v];
}
function escapes(int $n, int $at) {
    $kept = []; $s = 0;
    for ($i = 0; $i < $n; $i++) { $v = new Vec($i); $s += $v->x; if ($i % $at === 0) { $kept[] = $v; } if ($i % $at === 1) { $c = clone $v; } }
    $v->x = -1;
    return [$s, count($kept), $kept[1], $kept[count($kept) - 1], $c, $c == $v];
}
function observed(int $n, int $at) {
    $s = 0; $w = null; $seen = [];
    for ($i = 0; $i < $n; $i++) { $v = new Vec($i); $s += $v->len2(); if ($i === $at) { $w = WeakReference::create($v); $u = $v; } if ($i === $at + 2) { $seen[] = $w->get() === $u; $u = null; $seen[] = $w->get(); } }
    return [$s, $seen];
}
function conditional(int $n) {
    $v = new Untyped(0); $s = 0;
    for ($i = 0; $i < $n; $i++) { if ($i % 3 === 0) { $v = new Untyped($i); } else { $v->v = $v->v + 1; } $s += $v->v; if ($i % 2) { $w = new Untyped($i); } else { $w = new Untyped(1); } $s += $w->v; }
    return [$s, $v, $w];
}
// The kind of a property changes in a later round, and what the class takes.
function kinds(int $n, int $at) {
    $v = new Untyped(1); $s = 0;
    for ($i = 0; $i < $n; $i++) { $v = new Untyped($v->v); if ($i === $at) $v->v = 0.5; if ($i === 2 * $at) $v->v = [1]; if ($i === 2 * $at + 5) $v->v = 1; if ($v->v == 1) $s++; }
    return [$s, $v];
}
function ends(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $l = new Loud($i); $s += $l->n; $v = new Vec($i); $s += $v->x; }
    return $s;
}
function compared(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $v = new Vec(1, $i % 2); $w = new Vec(1, 1); if ($v == $w) $s++; if ($v === $w) $s += 1000; if ($v) $s++; }
    return [$s, $v == $w, spl_object_id($v) < spl_object_id($w)];
}
function many(int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $a = new Untyped($i); $b = new Untyped($a->v + 1); $c = new Untyped($b->v + 1); $d = new Untyped($c->v + 1); $e = new Untyped($d->v + 1);
        $s += $e->v; $b = null; $d = $a; unset($c);
    }
    return [$s, $a, $d, $e];
}

function run(string $name, ...$args): void {
    $result = $name(...$args); echo $name, ' '; var_dump($result); unset($result);
    $next = []; for ($k = 0; $k < 6; $k++) { $next[] = new T; echo spl_object_id($next[$k]), ' '; }
    echo "\n";
}
for ($pass = 0; $pass < 3; $pass++) {
    foreach ([1, 2, 77, 501] as $n) {
        foreach (['plain', 'vectors', 'chained', 'hands', 'static_new', 'readonly_new', 'discarded', 'locals', 'pairs', 'conditional', 'compared', 'many'] as $name) run($name, $n);
    }
    foreach ([[400, 100], [401, 101], [402, 390], [150, 1000]] as [$n, $at]) {
        run('halfway', $n, $at); run('missing', $n, $at); run('converts', $n, $at); run('escapes', $n + 200, $at % 97 + 3); run('observed', $n, $at); run('kinds', $n, $at);
    }
    run('ends', 90);
}
