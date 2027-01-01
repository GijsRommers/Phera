<?php
// What PHP code can see of an object that a native loop makes: its number, its
// identity, and everything that its class does when it comes and goes. Each
// loop runs often enough to be native, and `$at` is a round in which something
// looks. `crates/cli/tests/jit.rs` compares the output with PHP.
class T {}
class Point {
    public $tag = null;
    function __construct(public int $x, public float $y = 1) {}
    function sum() { return $this->x + $this->y; }
    function twice(): static { return new static($this->x * 2, $this->y); }
}
class Box { public $held = null; public ?Point $typed = null; public static $kept = null; }

/// How many new objects come before the first number that was not used yet.
function next_ids(int $n = 5): string { $new = []; $ids = []; for ($k = 0; $k < $n; $k++) { $new[] = $o = new T; $ids[] = spl_object_id($o); } return implode(' ', $ids); }

// 1. Numbers.
function numbers(int $n, int $at) {
    $before = new Point(1); $s = 0;
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $q = $p->twice(); $s += $q->sum(); if ($i === $at) { echo spl_object_id($before), spl_object_id($p), spl_object_id($q), ' ', next_ids(), "\n"; } }
    var_dump($before, $p, $q); return $s;
}
// Holes in the numbers: the last one freed is the first one used.
function holes(int $n, int $at) {
    $all = [new T, new T, new T, new T, new T, new T]; unset($all[4], $all[1], $all[3]); $s = 0;
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $q = new Point($i, 2); $s += $p->x; if ($i === $at) { $all[] = $r = new T; echo spl_object_id($r), "\n"; } }
    return [$s, spl_object_id($p), spl_object_id($q), next_ids()];
}
// Left between the new object and the end of the old one.
function between(int $n, int $at) {
    $p = new Point(0); $o = $p; $s = 0;
    for ($i = 0; $i < $n; $i++) { $o = $p; $p = new Point($i); $q = new Point($i === $at ? '7' : $i); $s += $q->x + $o->x; }
    return [$s, spl_object_id($o), spl_object_id($p), spl_object_id($q), next_ids()];
}

// 2. Classes that do more.
class Ends { function __construct(public int $n) {} function __destruct() { global $ends; if ($this->n % 50 === 0) echo "~{$this->n}#", spl_object_id($this), ' '; $ends++; } }
class EndsToo extends Ends {}
class Hooked { public int $n { get => $this->n + 1; set => $value * 2; } function __construct(int $n) { $this->n = $n; } }
class Magic { public $n = 1; function __get($name) { return "no $name"; } function __set($name, $v) { global $sets; $sets++; } }
class Copied { function __construct(public $n) {} function __clone() { $this->n++; } }
abstract class Shape { function __construct(public int $n) {} }
class Hidden { public $n = 1; private function __construct() {} static function make() { return new self; } }
class Shy { public $n = 1; protected function __construct(int $n = 4) { $this->n = $n; } }
class Bold extends Shy { static function make($n) { return new static($n); } static function other() { return new Shy(3); } }
class Empties { public int $a; public ?Point $b; public readonly int $c; function __construct(int $c) { if ($c % 40) $this->c = $c; } function a() { return $this->a; } }
class Old { public $n = 0; #[Deprecated('soon gone')] function __construct() { $this->n = 2; } }
#[AllowDynamicProperties] class Open { public $n = 1; }
#[Attribute] class Marked { function __construct(public $n = 3) {} #[NoDiscard] function n() { return $this->n; } }
enum Suit: int { case Red = 1; case Black = 2; function make(): Point { return new Point($this->value); } }
interface Named {}
class Wrong extends Exception { public $n = 1; }

function ends(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Ends($i); $f = new EndsToo($i + 1); $s += $e->n; } return $s; }
function hooked(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Hooked($i); $e->n = $e->n + 1; $s += $e->n; } return [$s, $e]; }
function magic(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Magic; $e->n = $i; $e->m = 1; $s += $e->n; } return [$s, $e, $e->q]; }
function copied(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Copied($i); $f = clone $e; $s += $f->n; } return [$s, $e, $f, $e == $f]; }
function empties(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Empties($i); if ($i > 150) { $e->a = $i; $s += $e->a(); } } return [$s, $e, isset($e->a), isset($e->c)]; }
function old(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Old; $s += $e->n; } return [$s, $e]; }
function open(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Open; if ($i % 90 === 89) $e->more = $i; $s += $e->n; } return [$s, $e]; }
function marked(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = new Marked; $s += $e->n(); } return [$s, $e]; }
function suits(int $n) { $s = 0; $e = Suit::Red; for ($i = 0; $i < $n; $i++) { $p = $e->make(); $s += $p->x; $e = $i % 80 === 79 ? Suit::Black : Suit::Red; } return [$s, $e, $p]; }
function hidden(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $e = Hidden::make(); $b = Bold::make($i); $c = Bold::other(); $s += $e->n + $b->n + $c->n; } return [$s, $e, $b, $c]; }
function refused(int $n, string $kind) {
    $s = 0; $p = null; $i = 0;
    try {
        switch ($kind) {
            case 'abstract': for (; $i < $n; $i++) { $p = new Point($i); if ($i === 170) $p = new Shape(1); $s += $p->x; } break;
            case 'interface': for (; $i < $n; $i++) { $p = new Point($i); if ($i === 170) $p = new Named; $s += $p->x; } break;
            case 'enum': for (; $i < $n; $i++) { $p = new Point($i); if ($i === 170) $p = new Suit; $s += $p->x; } break;
            case 'none': for (; $i < $n; $i++) { $p = new Point($i); if ($i === 170) $p = new Nowhere; $s += $p->x; } break;
            case 'internal': for (; $i < $n; $i++) { $p = new Point($i); if ($i > 170) { $a = new ArrayObject; $w = new Wrong('x'); } $s += $p->x; } break;
        }
    } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n"; unset($e); }
    return [$s, $i, $p, next_ids()];
}
// Without numbers: PHP uses one up here, and Phera does not yet.
function forbidden(int $n, bool $protected) {
    $s = 0; $p = null;
    try { for ($i = 0; $i < $n; $i++) { $p = new Point($i); if ($i === 170) $p = $protected ? new Shy(1) : new Hidden; $s += $p->x; } }
    catch (Error $e) { echo $e->getMessage(), ' ', $e->getLine(), ' ', $s, ' ', $p->x, "\n"; }
}
function lazy(int $n) {
    $class = new ReflectionClass(Point::class); $s = 0;
    $p = $class->newLazyGhost(function (Point $p) { echo "[ghost]"; $p->__construct(5); });
    $q = $class->newLazyProxy(function (Point $p) { echo "[proxy]"; return new Point(6); });
    for ($i = 0; $i < $n; $i++) { $s += $q->x; $r = $p; $s += $r->x; $p = new Point($i); }
    $p = $class->newLazyGhost(function (Point $p) { echo "[never]"; });
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $s += $p->x; }
    return [$s, $p, $q, next_ids()];
}

// 3. Objects that get out.
function returned(int $n, int $at) { for ($i = 0; $i < $n; $i++) { $p = new Point($i); $q = $p; if ($i === $at) return $p; } return [$p, $q, $p === $q]; }
function out(int $n, int $at) {
    $box = new Box; $list = []; $s = 0;
    for ($i = 0; $i < $n; $i++) {
        $p = new Point($i); $q = $p; $r = $p->twice(); $s += $r->x;
        if ($i === $at) $box->held = $p;
        if ($i === $at + 1) $box->typed = $q;
        if ($i === $at + 2) { $list[] = $p; $list['r'] = $r; $list[] = $q; }
        if ($i === $at + 3) Box::$kept = $r;
        if ($i === $at + 4) $f = fn() => $p;
        if ($i === $at + 5) { $ref = &$q; $ref->x = -1; echo $p->x, "\n"; unset($ref); }
        if ($i === $at + 6) { $p->tag = $r; $r->tag = 'text'; }
        if ($i === $at + 7) { $p->tag = $p; var_dump($p); $p->tag = null; }
        if ($i === $at + 8) { var_dump($p, $q === $p, $r); }
    }
    $q->x = 99;
    $same = isset($list[0]) && $list[0] === $list[1];
    $result = [$s, $box, $list, $same, Box::$kept, isset($f) ? $f() : null, $p, $q, $p === $q, next_ids()];
    Box::$kept = null; return $result;
}

// 4. Trouble in a constructor.
// Numbered: overflow, one that does not fit, a warning, division by zero, a
// deprecated conversion, an exception, and one two constructors down.
class Trouble {
    public int $n = 0; public $m = 0;
    function __construct(int $i, int $at, int $kind) {
        $this->m = $i;
        if ($i === $at) {
            if ($kind === 0) $this->m = PHP_INT_MAX + $i;
            if ($kind === 1) $this->n = PHP_INT_MAX + $i;
            if ($kind === 2) $this->m = $nothing;
            if ($kind === 3) $this->m = $i % ($i - $at);
            if ($kind === 4) $this->n = $i + 0.5;
            if ($kind === 5) throw new LogicException("at $i");
            if ($kind === 6) $this->m = (new Point($i))->x + (new Trouble($i, $at, 5))->n;
        }
        $this->n += $i;
    }
}
function trouble(int $n, int $at, int $kind) {
    $s = 0; $t = null;
    for ($i = 0; $i < $n; $i++) {
        try { $p = new Point($i); $o = $t; $t = new Trouble($i, $at, $kind); $s += $t->n; }
        catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), ' #', spl_object_id($e), "\n", $e->getTraceAsString(), "\n"; unset($e); }
    }
    return [$s, $t, $o, $p, next_ids()];
}
// The loop is inside the `try`, so that it can be native.
function troubled(int $n, int $at, int $kind) {
    $s = 0; $t = null; $p = null; $i = 0;
    try { for (; $i < $n; $i++) { $p = new Point($i); $o = $t; $t = new Trouble($i, $at, $kind); $s += $t->n; } }
    catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), ' #', spl_object_id($e), "\n", $e->getTraceAsString(), "\n"; unset($e); }
    return [$s, $i, $t, $o, $p, next_ids()];
}

// The call has given two numbers back in another order when it is left. The VM
// makes it again from the start, with the numbers as they were then.
class Twice {
    public int $n = 0;
    function __construct(int $i, int $at) {
        $a = new Point($i); $b = new Point($i); $this->n = $a->x + $b->x; unset($a); unset($b);
        $c = new Point($i); $d = new Point($i);
        if ($i === $at) echo spl_object_id($this), spl_object_id($c), spl_object_id($d), "\n";
        $this->n += $c->x + $d->x;
    }
}
function again(int $n, int $at) { $s = 0; for ($i = 0; $i < $n; $i++) { $t = new Twice($i, $at); $s += $t->n; } return [$s, $t, next_ids()]; }

// 5. Those who look from the side.
function weak(int $n, int $at) {
    $map = new WeakMap; $refs = []; $s = 0; $p = new Point(-1); $first = WeakReference::create($p); $map[$p] = 'first';
    for ($i = 0; $i < $n; $i++) {
        $o = $p; $p = new Point($i); $s += $p->x + $o->x;
        if ($i === $at) { $refs[] = WeakReference::create($p); $map[$p] = $i; echo count($map), $refs[0]->get() === $p ? 'same' : 'other', "\n"; }
        if ($i === $at + 1) { echo count($map), $refs[0]->get() === $o ? 'same' : 'other', "\n"; }
        if ($i === $at + 2) { echo count($map), $refs[0]->get() === null ? 'gone' : 'there', "\n"; }
    }
    $refs[] = $last = WeakReference::create($p); $map[$p] = 'last'; $o = null;
    $result = [$s, $first->get(), count($map), $last->get() === $p]; $p = null;
    return [$result, count($map), $last->get(), next_ids()];
}
function collected(int $n, int $at) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $q = new Point($i); $s += $q->x; if ($i === $at) { $p->tag = $p; $p = null; echo gc_collect_cycles(), ' ', next_ids(), "\n"; } }
    return [$s, gc_collect_cycles(), next_ids()];
}
function memory(int $n) {
    $s = 0; $p = null;
    for ($i = 0; $i < 5; $i++) { $p = new Point($i); $s += $p->x; }
    $before = memory_get_usage(); $peak = memory_get_peak_usage();
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $q = $p->twice(); $s += $q->x; }
    unset($q); return [$s, memory_get_usage() - $before < 1000, memory_get_peak_usage() - $peak < 100000];
}

// Each of these classes in a function that the loop calls after 100 rounds.
// Calls with fewer rounds come first. Otherwise the loop is left to the VM from
// the start where Tier 2 cannot do it.
function step_hidden(int $i) { $e = Hidden::make(); return $e->n + $i; }
function inside_hidden(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_hidden($i); } $s += step($i); } return $s; }
function step_shy(int $i) { $e = Bold::make($i); return $e->n; }
function inside_shy(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_shy($i); } $s += step($i); } return $s; }
function step_other(int $i) { $e = Bold::other(); return $e->n + $i; }
function inside_other(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_other($i); } $s += step($i); } return $s; }
function step_ends(int $i) { $e = new Ends($i); return $e->n; }
function inside_ends(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_ends($i); } $s += step($i); } return $s; }
function step_hooked(int $i) { $e = new Hooked($i); return $e->n; }
function inside_hooked(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_hooked($i); } $s += step($i); } return $s; }
function step_magic(int $i) { $e = new Magic; return $e->n + $i; }
function inside_magic(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_magic($i); } $s += step($i); } return $s; }
function step_old(int $i) { $e = new Old; return $e->n + $i; }
function inside_old(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_old($i); } $s += step($i); } return $s; }
function step_open(int $i) { $e = new Open; $e->n += $i; return $e->n; }
function inside_open(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_open($i); } $s += step($i); } return $s; }
function step_marked(int $i) { $e = new Marked; return $e->n() + $i; }
function inside_marked(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_marked($i); } $s += step($i); } return $s; }
function step_empties(int $i) { $e = new Empties($i); $e->a = $i; return $e->a(); }
function inside_empties(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_empties($i); } $s += step($i); } return $s; }
function step_wrong(int $i) { $e = new Wrong('a'); return $e->n + $i; }
function inside_wrong(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_wrong($i); } $s += step($i); } return $s; }
function step_copied(int $i) { $e = new Copied($i); $f = clone $e; return $f->n; }
function inside_copied(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_copied($i); } $s += step($i); } return $s; }
function step_suit(int $i) { $e = Suit::Black->make(); return $e->x + $i; }
function inside_suit(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_suit($i); } $s += step($i); } return $s; }
function step_typed(int $i) { $e = new Point($i, $i); $e->x += 2; return $e->x; }
function inside_typed(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_typed($i); } $s += step($i); } return $s; }
function step_nulled(int $i) { $e = new Point($i); $e->tag = $i; $e->tag = null; return $e->x; }
function inside_nulled(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 100) { $s += step_nulled($i); } $s += step($i); } return $s; }
function step(int $i) { return $i & 7; }

set_error_handler(function (int $no, string $message, string $file, int $line) { static $told = 0; if ($told++ < 60) echo "[$message $line; ", next_ids(3), "]\n"; return true; });
function run(string $name, ...$args): void { $result = $name(...$args); echo $name, ' ', json_encode($args), ' '; var_dump($result); unset($result); echo next_ids(), "\n"; }
$ends = $sets = 0;
for ($pass = 0; $pass < 4; $pass++) {
    foreach ([[300, 250], [301, 251], [300, 1000]] as $args) foreach (['numbers', 'holes', 'between', 'returned', 'out', 'again', 'weak', 'collected'] as $name) run($name, ...$args);
    foreach (['ends', 'hooked', 'magic', 'copied', 'empties', 'old', 'open', 'marked', 'suits', 'hidden', 'lazy', 'memory'] as $name) run($name, 201);
    foreach (['abstract', 'interface', 'enum', 'none', 'internal'] as $kind) run('refused', 200, $kind);
    for ($kind = 0; $kind < 7; $kind++) { run('trouble', 200, 150, $kind); run('troubled', 201, 151, $kind); }
}
foreach (['hidden', 'shy', 'other', 'ends', 'hooked', 'magic', 'old', 'open', 'marked', 'empties', 'wrong', 'copied', 'suit', 'typed', 'nulled'] as $name) {
    $name = "inside_$name";
    $name(99); $name(98); $name(97); $name(96); $name(95); $name(94);
    echo $name, ' ', $name(401), ' ', $name(402), ' ', $name(403), ' ', $name(404), ' ', next_ids(), "\n";
}
echo $ends, ' ', $sets, "\n";
foreach ([1, 2, 3, 4] as $pass) { forbidden(200, false); forbidden(200, true); }
