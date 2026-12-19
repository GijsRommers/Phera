<?php
// `clone` with and without `__clone()`, and spreads of every length.
class Plain { public $a = [1]; public $o; }
class Hook { public int $n = 0; public ?Plain $p = null; public function __clone() { $this->n++; if ($this->p !== null) { $this->p = clone $this->p; } } }
class Boom { public int $n = 0; public function __clone() { if ($this->n > 3) { throw new RuntimeException('no ' . $this->n); } $this->n++; } }
class Loud { public $x = 1; public function __clone() { echo "cloned ", (new Exception)->getTraceAsString(), "\n"; return 5; } }
class Hidden { private function __clone() { echo "hidden\n"; } public static function copy(Hidden $h) { return clone $h; } }
class Dest { public string $n = 'd'; public function __clone() { $this->n .= 'c'; } public function __destruct() { echo "~", $this->n, "\n"; } }
function pair(object $a, object $b): string { return get_class($a) . '/' . get_class($b) . '/' . ($a === $b ? 'same' : 'other'); }
function copies(object $o, int $i): object { $c = clone $o; return $c; }
function nested(Hook $h): string { return pair($h, clone $h) . (clone $h)->n; }
function boom(Boom $b): string { try { $b = clone $b; return 'ok' . $b->n; } catch (RuntimeException $e) { return $e->getMessage() . $e->getLine(); } }
function same(Hook $h): Hook { $h = clone $h; $h = clone $h; return $h; }
function hidden(Hidden $h): string { try { $x = clone $h; return 'made'; } catch (Error $e) { return $e->getMessage(); } }
function dest(Dest $d): string { $d = clone $d; $d = clone $d; return $d->n; }
class Who { public function me(): string { return get_class($this) . count(get_object_vars($this)); } }
class Who2 extends Who { public $q = 1; }
function pad(string $name, int $len = 2, string $with = '0', bool $left = true): string { return str_pad((string) strlen($name), $len, $with, $left ? STR_PAD_LEFT : STR_PAD_RIGHT); }
function padded(array $args): string { return pad(...$args); }
function counted() { $f = func_num_args(); return $f . '-' . count((new Exception)->getTrace()[0]['args'] ?? []); }
function spreads(array $a) { return counted(...$a); }
function fewer($a, $b = 2, $c = 3) { $e = new Exception; return json_encode($e->getTrace()[0]['args'] ?? 'none'); }
function spreadFewer(array $a) { return fewer(...$a); }
$h = new Hook; $h->p = new Plain; $b = new Boom; $w = new Who; $w2 = new Who2; $hid = new Hidden;
for ($i = 0; $i < 70; $i++) {
  $c = copies($h, $i); $n = nested($h); $s = same($h); $b = new Boom; $r = '';
  for ($j = 0; $j < 3; $j++) { $b->n = $j * 2; $r .= boom($b) . ' '; }
  $k = hidden($hid); $hc = Hidden::copy(...); $m = $w->me() . $w2->me();
  $p = padded(['abc']) . padded(['abc', 4]) . padded(['abc', 4, 'x', false]);
  $q = spreads([1, 2]) . spreads([]) . spreadFewer([1]) . spreadFewer([1, 2, 4]);
  if ($i % 66 == 0) { echo $c->n, $c->p === $h->p ? 'S' : 'D', ' ', $n, ' ', $s->n, ' ', $r, $k, ' ', $m, ' ', $p, ' ', $q, "\n"; $l = copies(new Loud, 1); echo $l->x, get_class($l), "\n"; echo dest(new Dest), "\n"; copies(new Dest, 1); }
}
var_dump(clone new Plain);
