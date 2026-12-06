<?php
// Native AOT parity fixture: what direct forms cover since A8.
// Built-ins behind their guard, `instanceof`, constants and class names,
// static properties, `$this->prop` and array reads in every mode,
// `parent::` / `static::` calls, `foreach` over arrays, and the restarts
// that keep them exact: a shadowed built-in, an undefined constant, an
// autoload, `__get`, a property hook, a missing key.
// The generated Rust for this file is committed as parity_direct_a8.rs and
// checked by tests/generated_parity.rs.

namespace Shadow {
    // Unqualified `strlen()` in this namespace is this function.
    function strlen($s) { return -1; }
    function size($s) { return strlen($s); }
}

namespace App {
    const LIMIT = 3;

    function size($s) { return strlen($s); }

    function kind($v) {
        if (is_int($v)) return 'int';
        if (is_string($v)) return 'string';
        if (is_array($v)) return 'array:' . count($v);
        if (is_bool($v)) return 'bool';
        if (is_null($v)) return 'null';
        if (is_float($v)) return 'float';
        return 'object:' . get_class($v);
    }

    function text(string $s): string {
        $t = trim($s);
        if (str_starts_with($t, 'x')) return strtoupper($t);
        if (str_ends_with($t, 'y')) return strtolower($t);
        if (str_contains($t, '-')) return substr($t, 0, strpos($t, '-'));
        return $t;
    }

    function pick(array $a, $k) {
        if (array_key_exists($k, $a)) return $a[$k];
        if (in_array($k, ['p', 'q'], true)) return 'listed';
        return isset($a['z']) ? 'z' : ($a['y'] ?? 'none');
    }

    function element(array $a, $k) { return $a[$k]; }

    function limit() { return LIMIT; }

    function later() { return LATER_A8; }

    function total(array $xs) {
        $sum = 0;
        foreach ($xs as $x) {
            $sum += $x;
        }
        return $sum;
    }

    function find(array $xs, $needle) {
        foreach ($xs as $key => $value) {
            if ($value === $needle) {
                return $key;
            }
        }
        return null;
    }

    // `first_a8` is a global function: an `InitCall` whose name falls back.
    function head($v) { return first_a8($v); }
    function headOf($o) { return first_a8($o->side); }

    function within(int $n, int $lo, int $hi): bool {
        if ($n < $lo) return false;
        if ($n > $hi) return false;
        return true;
    }
}

namespace {

    interface Shaped { public function area(): int; }

    function first_a8($v) { return is_array($v) ? ($v[0] ?? null) : $v; }

    class Base implements Shaped {
        const NAME = 'base';
        protected static array $registry = ['a' => 1, 'b' => 2];
        public static ?Base $default = null;
        public array $data = ['k' => 'v', 'n' => null];
        public int $side = 2;

        public function area(): int { return $this->side * $this->side; }
        public function firstOf(): mixed { return \App\head($this->data); }
        public function format(string $f): string { return static::NAME . ':' . $f; }
        public static function make(): string { return 'made ' . static::class; }
        public static function create(): string { return static::make(); }
        public static function registered(string $k) { return static::$registry[$k] ?? 0; }
        public static function known(string $k): bool { return isset(self::$registry[$k]); }
        public static function strict(string $k) { return self::$registry[$k]; }
        public static function instance(): Base { return self::$default ??= new Base(); }
        public function name(): string { return self::NAME . '/' . static::NAME . '/' . self::class; }
        public function has(string $k): bool { return isset($this->data[$k]); }
        public function read(string $k) { return $this->data[$k] ?? 'dflt'; }
        public function whoami(): string { return get_class($this); }
        public function same($other): bool { return $other instanceof self; }
        public function shaped($other): string { return $other instanceof Shaped ? 'shaped' : 'plain'; }
    }

    class Child extends Base {
        const NAME = 'child';
        public function rawFormat(string $f): string { return parent::format($f); }
        public function parentName(): string { return parent::NAME . '<' . static::NAME; }
        public function kind(): string { return \App\kind($this); }
    }

    // Carbon's `rawFormat`: `parent::` of a native method.
    class Stamp extends DateTime {
        public function rawFormat(string $f): string { return parent::format($f); }
        public function format(string $f): string { return 'own:' . $this->rawFormat($f); }
        public function zoneName(): string { return parent::getTimezone()->getName(); }
    }

    class Magic {
        private array $bag = ['x' => 'magic x'];
        public $plain = 'plain';
        public function __get($n) { echo "__get($n)\n"; return $this->bag[$n] ?? null; }
        public function __isset($n) { echo "__isset($n)\n"; return isset($this->bag[$n]); }
        public function x() { return $this->x; }
        public function hasX(): bool { return isset($this->x); }
        public function plain() { return $this->plain; }
    }

    class Hooked {
        public string $first = 'Ada';
        public string $full { get => $this->first . ' Lovelace'; }
        public function full(): string { return $this->full; }
    }

    function late_value() { return LateLoaded::VALUE; }

    function report(int $no, string $message, string $file, int $line): bool {
        echo "E$no: $message @$line\n";
        return true;
    }

    function run(): void {
        set_error_handler('report');
        spl_autoload_register(function ($class) {
            echo "autoload $class\n";
            if ($class === 'LateLoaded') {
                class LateLoaded { const VALUE = 'late'; }
            }
        });

        for ($i = 0; $i < 2; $i++) {
            echo App\size('abc'), ' ', Shadow\size('abc'), "\n";
            foreach ([1, 'a', [1, 2], true, null, 1.5, new Child] as $v) {
                echo App\kind($v), ' ';
            }
            echo "\n";
            echo App\text('  xyz '), ' ', App\text('ABy'), ' ', App\text('ab-cd'), ' ', App\text('plain'), "\n";
            $a = ['a' => 1, 'n' => null];
            echo App\pick($a, 'a'), ' ', var_export(App\pick($a, 'n'), true), ' ', App\pick($a, 'p'), ' ', App\pick($a, 'r'), "\n";
            echo App\element($a, 'a'), "\n";
            echo App\limit(), "\n";
            echo App\total([1, 2, 3]), ' ', App\total([]), ' ', App\find(['x' => 1, 'y' => 2], 2), ' ', var_export(App\find([1], 5), true), "\n";
            echo var_export(App\within(5, 1, 9), true), var_export(App\within(0, 1, 9), true), var_export(App\within(10, 1, 9), true), "\n";

            $b = new Base;
            $c = new Child;
            echo $b->format('f'), ' ', $c->rawFormat('r'), ' ', $c->parentName(), "\n";
            echo Base::make(), ' ', Child::make(), ' ', Base::create(), ' ', Child::create(), "\n";
            echo Base::registered('a'), Base::registered('z'), ' ', var_export(Base::known('b'), true), var_export(Base::known('q'), true), "\n";
            echo get_class(Base::instance()), ' ', var_export(Base::instance() === Base::instance(), true), "\n";
            echo $b->name(), ' ', $c->name(), "\n";
            echo var_export($b->has('k'), true), var_export($b->has('n'), true), ' ', $b->read('k'), ' ', $b->read('n'), ' ', $b->read('q'), "\n";
            echo $b->whoami(), ' ', $c->whoami(), ' ', $c->kind(), "\n";
            echo var_export($b->same($c), true), var_export($c->same($b), true), var_export($b->same('x'), true), ' ', $b->shaped($c), ' ', $b->shaped(new stdClass), "\n";
            echo $b->area(), ' ', App\head([7, 8]), ' ', App\head('s'), ' ', var_export($b->firstOf(), true), ' ', App\headOf($b), "\n";

            $s = new Stamp('2026-01-02 03:04:05', new DateTimeZone('UTC'));
            echo $s->format('Y-m-d H:i'), ' ', $s->rawFormat('D, d M Y \\Y'), ' ', $s->zoneName(), "\n";

            $m = new Magic;
            echo $m->x(), ' ', var_export($m->hasX(), true), ' ', $m->plain(), "\n";
            echo (new Hooked)->full(), "\n";
        }

        // Restarts that warn, throw or autoload: the canonical call does it.
        echo var_export(App\element(['a' => 1], 'b'), true), "\n";
        echo var_export(Base::strict('missing'), true), "\n";
        try {
            echo App\later(), "\n";
        } catch (Error $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
        define('LATER_A8', 'now defined');
        echo App\later(), ' ', App\later(), "\n";
        echo late_value(), ' ', late_value(), "\n";
        $values = [1, 2, 3];
        $ref = &$values[1];
        $ref = 20;
        echo App\total($values), ' ', App\find($values, 20), "\n";
        echo App\total([1, 'x' => 2.5]), "\n";
        try {
            echo App\total([1, []]), "\n";
        } catch (TypeError $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
        echo "done\n";
    }

    run();
}

namespace {
    // A conditional at the end of foreach can jump to the immediately
    // following back edge. Its direct form must use fallthrough there.
    function select_callbacks($type, $object, array $byType) {
        $result = [];
        foreach ($byType as $name => $callbacks) {
            if ($name === $type || $object instanceof $name) {
                $result = array_merge($result, $callbacks);
            }
        }
        return $result;
    }
    echo implode(',', select_callbacks('match', new stdClass, ['match' => ['a']])), "\n";
    echo implode(',', select_callbacks('other', new stdClass, [stdClass::class => ['b']])), "\n";
}
