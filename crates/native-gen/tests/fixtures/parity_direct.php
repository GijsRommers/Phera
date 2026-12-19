<?php
// Native AOT parity fixture: direct forms (Rust locals, Rust calls).
// Every call below is tried in the callee's direct form first; whatever
// that form cannot do without being seen (a warning, an exception, a
// conversion, a deep recursion) restarts the call the canonical way.
// The generated Rust for this file is committed as parity_direct.rs and
// checked by tests/generated_parity.rs.

function fib($n) { if ($n < 2) return $n; return fib($n - 1) + fib($n - 2); }

function add(int $a, int $b): int { return $a + $b; }

function half(float $x): float { return $x / 2; }

function widen(int $x): float { return $x; }

function label(string $name, string $suffix = '!', ?string $unit = null): string {
    return $name . $suffix . ($unit ?? '');
}

function divide(int $a, int $b): int { return intdiv_like($a, $b); }

function intdiv_like(int $a, int $b): int { return $a % $b; }

function outer_divide(int $a, int $b): int { return divide($a, $b) + 1; }

function depth(int $n): int { if ($n === 0) return 0; return 1 + depth($n - 1); }

function overflow(int $x): int|float { return $x + 1; }

class Shape {
    protected array $items = ['a' => ['x' => 1], 'b' => []];
    public int $count = 0;
    public function __construct(protected string $name) {}
    public function name(): string { return $this->name; }
    public function describe(string $prefix = 'shape'): string { return $prefix . ':' . $this->name(); }
    public function has(string $key): bool { return isset($this->items[$key]); }
    public function get(string $group, string $key, $default = null) { return $this->items[$group][$key] ?? $default; }
    public function enabled(string $group): bool { return $this->has($group) && !empty($this->items[$group]); }
    public function count(): int { return $this->count; }
    public static function unit(): int { return 2; }
    public function both(): int { return self::unit() + $this->count(); }
}

class Square extends Shape {
    public function name(): string { return 'square ' . $this->name; }
    public function parentName(): string { return parent::name(); }
}

class Untyped {
    public $value;
    public function value() { return $this->value; }
}

class Dies {
    public function __construct(public string $tag) {}
    public function tag(): string { return $this->tag; }
    public function __destruct() { echo "drop {$this->tag}\n"; }
}

abstract class Named {
    abstract public function label(): string;
    public function title(): string { return 'T:' . $this->label(); }
}

class First extends Named { public function label(): string { return 'first'; } }

class Second extends Named { public function label(): string { return 'second'; } }

class Keyed {
    protected $keyType = 'int';
    public function keyType() { return $this->keyType; }
}

class StringKeyed extends Keyed { protected $keyType = 'string'; }

function run(): void {
    echo fib(20), "\n";
    echo add(2, 3), " ", half(5.0), " ", widen(7), "\n";
    var_dump(widen(7));
    echo label('a'), " ", label('b', '?'), " ", label('c', '-', 'cm'), "\n";

    $shape = new Shape('base');
    $square = new Square('sq');
    for ($i = 0; $i < 3; $i++) {
        echo $shape->name(), " ", $square->name(), " ", $square->parentName(), "\n";
        echo $shape->describe(), " ", $square->describe('sq'), "\n";
        echo var_export($shape->has('a'), true), " ", var_export($shape->has('z'), true), "\n";
        echo $shape->get('a', 'x'), " ", $shape->get('a', 'y', 'none'), " ", var_export($shape->get('q', 'y'), true), "\n";
        echo var_export($shape->enabled('a'), true), var_export($shape->enabled('b'), true), var_export($shape->enabled('c'), true), "\n";
        $shape->count = $i;
        echo $shape->both(), " ", Shape::unit(), "\n";
    }

    // Restarts: a conversion, a type error, a warning, an exception.
    echo add('4', 5), "\n";
    try {
        echo add('four', 5), "\n";
    } catch (TypeError $e) {
        echo get_class($e), " line ", $e->getLine(), "\n";
    }
    try {
        echo outer_divide(7, 0), "\n";
    } catch (DivisionByZeroError $e) {
        echo get_class($e), ": ", $e->getMessage(), " line ", $e->getLine(), "\n";
        foreach ($e->getTrace() as $frame) {
            echo "  ", $frame['function'], ":", $frame['line'] ?? '-', "\n";
        }
    }
    echo outer_divide(7, 3), "\n";
    try {
        echo add(1), "\n";
    } catch (ArgumentCountError $e) {
        echo get_class($e), "\n";
    }
    $untyped = new Untyped;
    var_dump($untyped->value());
    $untyped->value = [1, 2];
    var_dump($untyped->value());
    echo depth(300), "\n";
    var_dump(overflow(PHP_INT_MAX));
    echo overflow(41), "\n";

    // An abstract method's callers; a form restarted until it turns off.
    $named = [new First, new Second];
    $sum = 0;
    $titles = '';
    for ($i = 0; $i < 600; $i++) {
        $sum += add('4', $i);
        $titles = $named[$i % 2]->title();
    }
    echo $sum, " ", $titles, " ", add(1, 2), "\n";
    // A property a subclass redeclares, read for receivers of both classes.
    $keyed = [new Keyed, new StringKeyed];
    $types = [];
    for ($i = 0; $i < 6; $i++) {
        $types[] = $keyed[$i % 2]->keyType();
    }
    echo implode(' ', $types), "\n";

    // Objects with destructors: the guarded loop runs canonical code.
    $first = new Dies('first');
    echo $first->tag(), "\n";
    $first = new Dies('second');
    echo $first->tag(), "\n";
    unset($first);
    echo "done\n";
}

run();

// Each direct call must decline before a NaN coercion invokes the handler.
function conditionBranch($v) { return $v ? 1 : 0; }
function conditionNot($v) { return !$v; }
function conditionCast($v) { return (bool) $v; }
function conditionWarning($severity, $message, $file, $line) {
    echo "$line $message\n";
    return true;
}
set_error_handler('conditionWarning');
var_dump(conditionBranch(NAN), conditionNot(NAN), conditionCast(NAN));
restore_error_handler();
