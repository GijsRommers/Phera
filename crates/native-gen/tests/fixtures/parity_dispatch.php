<?php
// Native AOT parity fixture: `switch` dispatched with one `match`, `echo`,
// runs of `Clear`, and calls to bodies native-gen names statically
// (`$this->method()`, `self::`, `parent::`, `new static`), including the
// cases where the named body is not the one PHP calls: an override, late
// static binding and `__call`. The generated Rust for this file is
// committed as parity_dispatch.rs and checked by tests/generated_parity.rs.

function op_name(int $op): string {
    switch ($op) {
        case 0: return 'zero';
        case 1: return 'one';
        case -2: return 'minus two';
        case 3: return 'three';
        case 1: return 'never';
        case 40: return 'forty';
        default: return 'other';
    }
}

function unit_of(mixed $name): int {
    switch ($name) {
        case 'year': return 1;
        case 'month': return 2;
        case 'day': return 3;
        case "a\"b\\c\n": return 4;
        case '': return 5;
        case 'day': return 6;
        default: return 0;
    }
}

// A numeric case: `==` may compare as numbers, so no `match`.
function numeric_case(mixed $name): string {
    switch ($name) {
        case 'x': return 'x';
        case 'y': return 'y';
        case 'z': return 'z';
        case '10': return 'ten';
        default: return 'none';
    }
}

// No default: an unmatched subject runs on after the switch.
function no_default(string $name): string {
    $out = 'start';
    switch ($name) {
        case 'a': $out .= '-a';
        case 'b': $out .= '-b'; break;
        case 'c': $out .= '-c'; break;
        case 'd': $out .= '-d'; break;
    }
    return $out . '-end';
}

class Model {
    protected string $primaryKey = 'id';

    public function getKeyName(): string { return $this->primaryKey; }

    public function qualified(): string { return 'models.' . $this->getKeyName(); }

    public static function make(): static { return new static(); }

    public static function label(): string { return self::prefix() . static::class; }

    private static function prefix(): string { return 'class '; }

    public function describe(): string { return static::class . ':' . $this->kind(); }

    protected function kind(): string { return 'model'; }

    public function fail(int $n): int {
        if ($n > 2) {
            throw new RuntimeException("too big $n");
        }
        return $n;
    }

    public function tryFail(int $n): string {
        try {
            return 'ok ' . $this->fail($n);
        } catch (RuntimeException $e) {
            return 'caught ' . $e->getMessage() . ' at line ' . $e->getLine();
        }
    }

    public function trace(): string { return $this->where(); }

    public function where(): string {
        $t = debug_backtrace();
        return $t[0]['function'] . ':' . $t[0]['line'] . ' < ' . $t[1]['function'] . ':' . $t[1]['line'];
    }

    // Deeper than the native depth bound.
    public function down(int $n): int { return $n === 0 ? 0 : 1 + $this->down($n - 1); }
}

class User extends Model {
    protected string $primaryKey = 'uuid';

    // `$this->kind()` in Model names Model::kind; for a User it is this one.
    protected function kind(): string { return 'user'; }

    public function qualified(): string { return 'users.' . parent::qualified(); }
}

class Magic {
    public function __call(string $name, array $args): string { return "magic $name(" . implode(',', $args) . ')'; }

    public function run(): string { return $this->missing(1, 2); }
}

class Shout {
    public function __toString(): string { return 'SHOUT'; }
}

function show(Model $model): string {
    return $model->getKeyName() . ' ' . $model->qualified() . ' ' . $model->describe();
}

echo op_name(0), ' ', op_name(1), ' ', op_name(-2), ' ', op_name(3), ' ', op_name(40), ' ', op_name(7), "\n";
echo unit_of('year'), unit_of('month'), unit_of('day'), unit_of("a\"b\\c\n"), unit_of(''), unit_of('week'), "\n";
echo unit_of(null), unit_of(true), unit_of(0), unit_of('0'), unit_of(1.5), "\n";
echo numeric_case('1e1'), ' ', numeric_case('10'), ' ', numeric_case(10), ' ', numeric_case('y'), ' ', numeric_case('w'), "\n";
echo no_default('a'), ' ', no_default('c'), ' ', no_default('q'), "\n";
echo show(new Model()), "\n";
echo show(User::make()), "\n";
echo Model::label(), ' ', User::label(), "\n";
echo (new Model())->tryFail(1), ' / ', (new User())->tryFail(5), "\n";
echo (new User())->trace(), "\n";
echo (new User())->down(100), "\n";
echo (new Magic())->run(), "\n";
echo 1.5, ' ', true, false, null, ' ', new Shout(), ' ', -42, "\n";
