<?php
// Objects that nothing but the variables of a loop holds, which the loop puts
// back where they were. `crates/cli/tests/jit.rs` compares the output with PHP.
interface Link { public function next(Link $value): Link; }
class First implements Link {
    public int $i = 0; public $f = 0.5;
    public function next(Link $value): Link { return $value; }
    public function me(): static { return $this; }
    public function add(int $by): static { $this->i += $by; return $this; }
    public function mul($by): self { $this->f = $this->f * $by + 1; return $this; }
    public function strict(int $by): static { $this->i += $by; if ($by === 777) throw new LogicException('strict'); return $this; }
    public function maybe($i) { return $i % 50 === 49 ? null : $this; }
}
class Second extends First { public function next(Link $value): Link { return $value; } }
class Loud extends First { public function __construct(public string $name) {} public function __destruct() { echo "[{$this->name} goes]"; } }
class Tells extends First { public function __construct(public First $to) {} public function __destruct() { $this->to->i += 1000; } }

function links(int $n, $make) { $a = $make('a'); $b = $make('b'); for ($i = 0; $i < $n; $i++) { $a = $a->next($b); $b = $b->next($a); } return [$a === $b, $a]; }
function fluent(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $q = $q->add($i); } return $q; }
function chain(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $q = $q->add($i)->mul(0.5)->add(1); } return $q; }
function moved(int $n, $make) { $q = $make('q'); $p = null; for ($i = 0; $i < $n; $i++) { $p = $q; $p = $p->add(1); $q = $p->me(); } return [$p === $q, $q]; }
// Lost in the last round, or put back as another one.
function lost(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $q = $q->add(1); if ($i === $n - 2) { $q = null; echo '(lost)'; break; } } return [$q, $i]; }
function removed(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $q = $q->add(1); if ($i === $n - 2) { unset($q); echo '(removed)'; break; } } return [isset($q), $i]; }
function number(int $n, $make) { $q = $make('q'); $s = 0; for ($i = 0; $i < $n; $i++) { if (is_object($q)) { $q = $q->add(1); $s += $q->i; } if ($i === 700) { $q = 5; echo '(number)'; } } return [$q, $s]; }
function replaced(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $q = $q->add(1); if ($i % 400 === 399) { $q = $make("q$i"); echo '(made)'; } } return $q; }
function maybe(int $n, $make) { $q = $make('q'); for ($i = 0; $i < $n; $i++) { $r = $q->maybe($i); $q = $r ?? $q; } return [$q, $r]; }
function swapped(int $n, $make) { $a = $make('a'); $b = $make('b'); for ($i = 0; $i < $n; $i++) { $t = $a; $a = $b; $b = $t; $a->add(1); } return [$a, $b]; }
function weak(int $n, $make) { $q = $make('q'); $w = WeakReference::create($q); for ($i = 0; $i < $n; $i++) { $q = $q->add($i); } $same = $w->get() === $q; $q = null; return [$same, $w->get()]; }
function throws(int $n, $make) { $q = $make('q'); try { for ($i = 0; $i < $n; $i++) { $q = $q->strict($i); } } catch (LogicException $e) { return [$q, $i, $e->getMessage()]; } return $q; }
// The destructor changes what the loop reads next.
function heard(int $n, $make) { $o = $make('o'); $s = 0; $q = new Tells($o); for ($i = 0; $i < $n; $i++) { $q = $q->add(1); $s += $o->i; if ($i === $n - 2) { $q = null; $s += $o->i; break; } } return [$s, $o, $i]; }
function told(int $n, $make) { $o = $make('o'); $s = 0; $q = new Tells($o); $p = new Tells($o); for ($i = 0; $i < $n; $i++) { $q = $q->add(1); $p = $p->add(2); if ($i === $n - 3) { $p = $q; } $s += $o->i; } return [$s, $o, $i, $p === $q]; }
// The result is the only one left for a moment.
function temporary(int $n, $make) { $s = 0; $q = $make('q'); for ($i = 0; $i < $n; $i++) { $r = $q; $q = null; $q = $r->me(); $r = null; $s += $q->add(1)->i; } return [$s, $q]; }

$plain = fn($name) => new Second;
$loud = fn($name) => new Loud($name);
foreach (['links', 'fluent', 'chain', 'moved', 'lost', 'removed', 'number', 'replaced', 'maybe', 'swapped', 'weak', 'throws', 'heard', 'told', 'temporary'] as $name) {
    foreach ([$plain, $loud] as $make) foreach ([300, 301, 302, 303, 1000, 1500] as $n) {
        $result = $name($n, $make);
        echo $name, ' ', $n, ' ', json_encode($result), ' ', spl_object_id(new stdClass);
        unset($result);
        echo "\n";
    }
}
