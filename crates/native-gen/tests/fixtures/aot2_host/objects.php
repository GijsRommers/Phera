<?php
// Objects that come and go in compiled code: their numbers, what is left in
// the memory a new one takes over, and every kind of declared property.
class Point { public int $x = 0; public ?string $name = null; public array $list = []; public mixed $any; }
class Pair { public $a = 1; public $b = 2.5; }
class Wide { public $a = 1; public $b = 2; public $c = 3; public $d = 4; public $e = 5; public $f = 'six'; }
class Holder { public ?Point $point = null; public ?Holder $next = null; }
#[AllowDynamicProperties] class Loose { public int $n = 1; }
class Counted { public static int $made = 0; public int $id; public function __construct(public string $tag) { $this->id = ++self::$made; } }
class Hooked { public $x = 3; public function __get($name) { return "magic $name"; } }

function numbers(int $rounds): array {
    $seen = [];
    for ($i = 0; $i < $rounds; $i++) {
        $p = new Point;
        $p->x = $i;
        $seen[] = spl_object_id($p) . ':' . $p->x;
        $q = $i % 2 ? new Pair : new Point;
        $seen[] = spl_object_id($q);
        $p = null;
        $r = new Pair;
        $seen[] = spl_object_id($r);
        unset($q);
        $s = new Point;
        $seen[] = spl_object_id($s) . ',' . $s->x;
    }
    return $seen;
}

function fresh(int $rounds): string {
    $out = '';
    for ($i = 0; $i < $rounds; $i++) {
        $p = new Point;
        $out .= $p->x . '/' . ($p->name ?? 'none') . '/' . count($p->list) . (isset($p->any) ? '!' : '') . ' ';
        $p->x = 100 + $i;
        $p->name = "name $i of a point";
        $p->list[] = $i;
        $p->list['k'] = [$i];
        $p->any = $p->name;
        $out .= $p->x . '/' . $p->name . '/' . count($p->list) . '/' . $p->any . "\n";
    }
    return $out;
}

function numbers_of_kinds(Pair $pair): string {
    $values = [1, PHP_INT_MAX, 1 << 50, -1, 0.5, true, null, 'short', 'a string that needs a cell', [], [1, 2], $pair];
    $out = '';
    foreach ($values as $value) {
        $pair->a = $value;
        $out .= json_encode($pair->a === $value) . gettype($pair->a) . ' ';
        $pair->a = 7;
        $out .= $pair->a . ' ';
    }
    $pair->a = 0;
    return $out;
}

function wide(int $rounds): int {
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $w = new Wide;
        $sum += $w->a + $w->e + strlen($w->f);
        $w->a = $i;
        $w->e = $w->a + 1;
        $w->f = 'changed';
        $sum += $w->a + $w->e;
    }
    return $sum;
}

function chain(int $length): string {
    $first = null;
    for ($i = 0; $i < $length; $i++) {
        $next = new Holder;
        $next->next = $first;
        $next->point = new Point;
        $next->point->x = $i;
        $first = $next;
    }
    $ids = [];
    for ($at = $first; $at !== null; $at = $at->next) {
        $ids[] = spl_object_id($at) . '-' . spl_object_id($at->point) . '-' . $at->point->x;
    }
    // Each holder gives up its point, then itself.
    while ($first !== null) {
        $rest = $first->next;
        $first->next = null;
        $first = $rest;
    }
    $at = $next = $rest = null;
    $made = [];
    for ($i = 0; $i < 2 * $length; $i++) {
        $made[] = new Pair;
        $ids[] = spl_object_id($made[$i]);
    }
    return implode(' ', $ids);
}

function weak(int $rounds): string {
    $out = '';
    $map = new WeakMap;
    for ($i = 0; $i < $rounds; $i++) {
        $p = new Point;
        $ref = WeakReference::create($p);
        $out .= $ref->get() === $p ? 'same ' : 'other ';
        $map[$p] = $i;
        $out .= count($map);
        $p = new Point;
        $out .= $ref->get() === null ? ' gone ' : ' alive ';
        $out .= count($map) . "\n";
    }
    return $out;
}

function loose(int $rounds): string {
    $out = '';
    for ($i = 0; $i < $rounds; $i++) {
        $l = new Loose;
        $out .= json_encode($l);
        $l->extra = $i;
        $l->n = $i;
        $out .= json_encode($l);
    }
    return $out;
}

function referenced(): string {
    $p = new Point;
    $r = &$p->x;
    $r = 5;
    $out = $p->x;
    $p->x = 6;
    $out .= $r;
    unset($r);
    $p->x = 7;
    $list = &$p->list;
    $list[] = 'by reference';
    return $out . $p->x . json_encode($p->list);
}

function unassigned(): string {
    $p = new Point;
    $out = '';
    try { $out .= $p->any; } catch (Error $e) { $out .= $e->getMessage(); }
    unset($p->x);
    try { $out .= $p->x; } catch (Error $e) { $out .= $e->getMessage(); }
    $p->x = 9;
    $h = new Hooked;
    unset($h->x);
    $out .= $h->x;
    try { $p->x = 'abc'; } catch (TypeError $e) { $out .= $e->getMessage(); }
    return $out . $p->x;
}

function counted(int $rounds): string {
    $out = '';
    for ($i = 0; $i < $rounds; $i++) {
        $c = new Counted("tag $i");
        $out .= $c->id . $c->tag . spl_object_id($c) . ' ';
        $d = clone $c;
        $out .= spl_object_id($d) . ' ';
    }
    return $out;
}

function failing(int $rounds): string {
    $out = '';
    for ($i = 0; $i < $rounds; $i++) {
        $p = new Point;
        try {
            if ($i % 2) { throw new LogicException("at $i"); }
            $p = new Point;
        } catch (LogicException $e) {
            $out .= $e->getMessage() . spl_object_id($e) . ' ';
        }
        $e = null;
        $out .= spl_object_id($p) . ' ';
    }
    return $out;
}

echo implode(' ', numbers(6)), "\n", fresh(4), numbers_of_kinds(new Pair), "\n", wide(5), "\n";
echo chain(4), "\n", chain(3), "\n", weak(3), loose(3), "\n", referenced(), "\n", unassigned(), "\n";
echo counted(4), "\n", failing(5), "\n";
$total = 0;
for ($i = 0; $i < 70000; $i++) {
    $point = new Point;
    $point->x += $i;
    $total += $point->x + $point->x;
    $other = new Pair;
    $other->a = $point;
}
echo $total, ' ', spl_object_id($point), ' ', spl_object_id($other), "\n";
$point = $other = null;
var_dump(new Point, new Pair);
