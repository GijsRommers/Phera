<?php
// Property slots, direct and two-way calls, getters that disappear into
// their callers, constructors, statics and destructors.

interface Shape { public function area(): float; public function name(): string; }

abstract class Base implements Shape {
    protected static int $made = 0;
    const UNIT = 'cm';
    public function __construct(protected string $label) { self::$made++; }
    public function name(): string { return $this->label; }
    public function describe(string $prefix = 'shape'): string {
        return $prefix . ':' . $this->name() . static::UNIT;
    }
    public static function made(): int { return static::$made; }
}

final class Rect extends Base {
    const UNIT = 'in';
    public function __construct(private float $w, private float $h) { parent::__construct('rect'); }
    public function area(): float { return $this->w * $this->h; }
    public function width(): float { return $this->w; }
    public function scale(float $by): static { return new static($this->w * $by, $this->h); }
}

final class Circle extends Base {
    private const PI = 3.0;
    public function __construct(private float $r) { parent::__construct('circle'); }
    public function area(): float { return self::PI * $this->square($this->r); }
    private function square(float $v): float { return $v * $v; }
    public function tags(): array { return [$this->label, 'round', 'n' => 3]; }
}

final class Counter {
    public int $n = 0;
    public ?Counter $next = null;
    public $mixed;
    private array $seen = [];
    private string $log = '';
    private static array $cache = [];
    public function count(): int { return $this->n; }
    public function isEmpty(): bool { return $this->n === 0; }
    public function hit(string $key, int $by = 1): int {
        $this->seen[$key] = ($this->seen[$key] ?? 0) + $by;
        $this->n += $by;
        $this->log .= $key;
        return $this->n++;
    }
    public function list(): array { return $this->seen; }
    public function log(): string { return $this->log; }
    public function has(string $key): bool { return isset($this->seen[$key]); }
    public function forget(string $key): void { unset($this->seen[$key]); }
    public function link(?Counter $next): static { $this->next = $next; return $this; }
    public function depth(): int { return $this->next === null ? 1 : 1 + $this->next->depth(); }
    public static function remember(string $key, string $value): string {
        if (isset(self::$cache[$key])) { return self::$cache[$key]; }
        return self::$cache[$key] = $value;
    }
    public static function nest(string $key, string $sub, int $value): int {
        return self::$cache[$key][$sub] = $value;
    }
}

final class Noisy {
    public function __construct(private string $name) {}
    public function name(): string { return $this->name; }
    public function __destruct() { echo '~', $this->name, ' '; }
}

final class Magic {
    private array $data = ['a' => 1];
    public function __get(string $name) { return 'magic ' . $name; }
    public function __call(string $name, array $args) { return $name . count($args); }
}

// One receiver class, two, and one nobody knows.
function total(Rect $rect, int $rounds): float {
    $sum = 0.0;
    for ($i = 0; $i < $rounds; $i++) { $sum += $rect->area() + $rect->width(); }
    return $sum;
}
function either(Shape $shape): string { return $shape->name() . '=' . $shape->area(); }
function unknown($thing): string { return $thing->describe('any'); }
function busy(Counter $counter, int $n): int {
    while (!$counter->isEmpty() && $n > 0) { $counter->hit('b' . $n % 2, $n); $n--; }
    return $counter->count();
}
function replace_noisy(string $first, string $second): string {
    $noisy = new Noisy($first);
    $noisy = new Noisy($second);
    echo '[set] ';
    return $noisy->name();
}
function drop_result(): void { make_noisy('r'); echo '[after] '; }
function make_noisy(string $name): Noisy { return new Noisy($name); }
function chained(): string { return make_noisy('tmp')->name(); }
function keep(array $items): int { $items[] = new Noisy('kept'); return count($items); }
// The loop variable is the last to hold what the body put in it.
function rolling(array $names): int {
    $count = 0;
    foreach ($names as $key => $value) {
        echo $key, '=', $value, ' ';
        $value = new Noisy($value);
        $count++;
    }
    echo '[end] ';
    return $count;
}
function sweep(array $rows): int {
    $sum = 0;
    foreach ($rows as $row) { $sum += count($row); $row = [$row, $sum]; }
    return $sum;
}
// Arguments wait for the call while later ones are evaluated.
function triple(string $a, string $b, array $c, string $d): string { return $a . $b . count($c) . $d; }
function waiting(string $a, Counter $counter): string {
    return triple($a . '-', make_noisy($a)->name(), [$a, $counter], $counter->isEmpty() ? 'none' : 'n' . $counter->count());
}
function fluent(Counter $counter): int { return $counter->link($counter)->link(null)->link(new Counter)->depth(); }
function holds(Base $base): string { $base = [$base, $base->name()]; return $base[1]; }
function magic(Magic $m): string { return $m->missing . $m->call(1, 2); }
function property(object $o) { return $o->n; }
function write(object $o, $v): void { $o->mixed = $v; }
function widen(Rect $r): float { return $r->scale(2)->area(); }

function show($value): string {
    if (is_array($value)) {
        $parts = [];
        foreach ($value as $key => $element) { $parts[] = $key . ':' . show($element); }
        return '[' . implode(' ', $parts) . ']';
    }
    if ($value === null) { return 'null'; }
    if (is_bool($value)) { return $value ? 'true' : 'false'; }
    if (is_float($value)) { return 'float ' . $value; }
    return is_string($value) ? "'" . $value . "'" : (string) $value;
}

$rect = new Rect(2.0, 3.0);
$circle = new Circle(1.5);
echo total($rect, 10), ' ', either($rect), ' ', either($circle), ' ', widen($rect), "\n";
echo unknown($rect), ' ', $circle->describe(), ' ', Base::made(), "\n";
echo implode(',', $circle->tags()), "\n";
$counter = new Counter;
$counter->hit('a');
echo busy($counter, 5), ' ', $counter->log(), ' ', implode(',', $counter->list()), "\n";
echo show($counter->has('a')), show($counter->has('zz')), "\n";
$counter->forget('a');
echo show($counter->has('a')), show(property($counter)), "\n";
echo (new Counter)->link($counter->link(null))->depth(), "\n";
echo replace_noisy('one', 'two'), "\n";
drop_result(); echo "\n";
echo chained(), "\n";
echo keep([1, 2]), "\n";
echo rolling(['a' => 'x', 'b' => 'y', 'z']), ' ', sweep([[1], [2, 3], []]), "\n";
echo waiting('arg', $counter), ' ', waiting('arg', new Counter), ' ', fluent($counter), ' ', holds($rect), "\n";
$counter->link(null);
echo magic(new Magic), "\n";
write($counter, [1, $rect]);
write($counter, new Noisy('held'));
write($counter, null);
echo Counter::remember('k', 'first'), ' ', Counter::remember('k', 'second'), ' ';
echo Counter::nest('n', 'x', 7), Counter::nest('n', 'y', 8), ' ', Counter::remember('s', 'seen'), "\n";
echo "\n";
