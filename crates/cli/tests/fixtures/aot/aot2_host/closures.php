<?php

// Closures: made and called by compiled code, with what they captured, the
// class around them, and what `bindTo()` makes of that.

set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    echo "[$level] $message on line $line\n";

    return true;
});

function apply(callable $do, mixed ...$with): mixed
{
    return $do(...$with);
}

function each_of(array $items, Closure $do): array
{
    $out = [];
    foreach ($items as $key => $item) {
        $out[$key] = $do($item, $key);
    }

    return $out;
}

function plain(int $rounds): array
{
    $add = 3;
    $name = 'n';
    $list = [1, 2];
    $sum = 0;
    $by = static fn (int $x): int => $x + $add;
    $text = function ($x) use ($name, $list) {
        $list[] = $x;

        return $name . $x . count($list);
    };
    for ($i = 0; $i < $rounds; $i++) {
        $sum += $by($i);
        $last = $text($i);
        $add = 100;
        $name = 'changed';
    }

    return [$sum, $last, $list, $by('4'), each_of(['a' => 1, 'b' => 2], fn ($v, $k) => $k . $v . $add)];
}
echo json_encode(plain(100)), "\n";
try {
    plain(1);
    $typed = (static fn (int $x): int => $x);
    $typed('many');
} catch (TypeError $e) {
    echo substr($e->getMessage(), 0, 60), ' ', $e->getLine(), "\n";
}

class Shape
{
    private int $secret = 7;

    protected static int $made = 0;

    public function __construct(private string $name = 'shape') {}

    public function reader(): Closure
    {
        return fn (int $by = 2) => $this->name . ':' . $this->secret * $by . ':' . static::class . ':' . self::class;
    }

    public function writer(string $to): Closure
    {
        return function () use ($to): string {
            $this->name = $to;
            $this->secret++;
            self::$made++;

            return $this->hidden() . static::$made;
        };
    }

    private function hidden(): string
    {
        return "hidden {$this->name} {$this->secret}";
    }

    public static function maker(): Closure
    {
        return static function (string $name) {
            static::$made++;

            return new static($name);
        };
    }

    public function nested(int $a): int
    {
        $outer = function (int $b) use ($a) {
            $inner = fn (int $c): int => $a * 100 + $b * 10 + $c + $this->secret;

            return $inner(3) + array_sum(array_map(fn ($x) => $x + $a + $b, [1, 2]));
        };

        return $outer(2);
    }

    public function detached(): Closure
    {
        return static fn () => isset($this) ? 'this' : 'none';
    }
}

class Round extends Shape
{
    private int $secret = 1000;

    private function hidden(): string
    {
        return 'not this one';
    }
}

function shapes(int $rounds): string
{
    $shape = new Shape('one');
    $round = new Round('two');
    $out = '';
    for ($i = 0; $i < $rounds; $i++) {
        $read = $i % 2 ? $shape->reader() : $round->reader();
        $write = $shape->writer("w$i");
        $out = $read() . '|' . $read(3) . '|' . $write() . '|' . $shape->nested($i) . '|' . ($shape->detached())();
    }

    return $out;
}
echo shapes(40), "\n";
$make = Round::maker();
for ($i = 0; $i < 3; $i++) {
    $made = $make("m$i");
}
echo $made::class, ' ', $made->reader()(), "\n";

// Bound to something else.
$shape = new Shape('mine');
$read = $shape->reader();
$other = new Shape('theirs');
echo $read(), ' ', $read->bindTo($other)(), ' ', $read->bindTo(new Round('r'))(), ' ', $read->call($other, 5), "\n";
class Stranger
{
    private string $name = 'stranger';

    private int $secret = 1;
}
echo Closure::bind($read, new Stranger(), Stranger::class)(4), "\n";
$free = function () {
    return isset($this) ? $this->name . self::class : 'free';
};
echo $free(), ' ', Closure::bind($free, new Stranger(), Stranger::class)(), ' ', $free(), "\n";
try {
    $lost = Closure::bind(function () { return $this->name; }, null, Shape::class);
    $lost();
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}

// Captured variables: missing ones, objects, references, static ones.
function captured(bool $set): array
{
    if ($set) {
        $maybe = 'set';
    }
    $quiet = fn () => $maybe ?? 'missing';
    $warned = function () use ($maybe) {
        return $maybe;
    };
    $count = 0;
    $counts = function () use (&$count) {
        static $calls = 0;
        $calls++;

        return ++$count * 10 + $calls;
    };
    $counts();
    $again = clone $counts;

    return [$quiet(), $warned(), $counts(), $again(), $count];
}
echo json_encode(captured(true)), "\n", json_encode(captured(false)), "\n";

class Told
{
    public function __construct(public string $name) {}

    public function __destruct()
    {
        echo "gone {$this->name}\n";
    }
}
function holding(): string
{
    $told = new Told('captured');
    $ask = fn () => $told->name;
    unset($told);
    echo "still ", $ask(), "\n";
    $ask = null;
    echo "after\n";
    $moved = (function () {
        $inner = new Told('inside');

        return $inner->name;
    })();

    return $moved;
}
echo holding(), "\n";

// Traces, and exceptions through callbacks of built-in functions.
function failing(int $depth): Closure
{
    return function (int $x) use ($depth) {
        if ($x > $depth) {
            throw new LogicException("at $x");
        }

        return $x;
    };
}
function trace(Throwable $e): string
{
    $names = array_map(fn ($frame) => ($frame['class'] ?? '') . ($frame['type'] ?? '') . preg_replace('/\{closure:.*:(\d+)\}/', 'closure $1', $frame['function']) . '(' . count($frame['args'] ?? []) . ')', $e->getTrace());

    return $e->getMessage() . ' ' . $e->getLine() . ' ' . implode(' < ', $names);
}
foreach ([3, 1, 0] as $depth) {
    try {
        echo implode(',', array_map(failing($depth), [1, 2])), "\n";
        echo implode(',', each_of([1, 2], failing($depth))), "\n";
    } catch (LogicException $e) {
        echo trace($e), "\n";
    }
}
class Thrower
{
    public function run(): Closure
    {
        return function () {
            return $this->fail();
        };
    }

    private function fail(): never
    {
        throw new LogicException('inside');
    }
}
try {
    apply((new Thrower())->run());
} catch (LogicException $e) {
    echo trace($e), "\n";
}

$list = [5, 3, 9, 1];
usort($list, fn ($a, $b) => $a <=> $b);
echo implode(' ', $list), ' ', implode(' ', array_filter($list, fn ($x) => $x > 2)), ' ', array_reduce($list, fn ($sum, $x) => $sum + $x, 0), "\n";

// Other ways to call one, and other kinds of closures.
$more = function ($first, $second = 'default', ...$rest) {
    return $first . $second . count($rest) . func_num_args();
};
echo $more(1), $more(1, 2), $more(1, 2, 3, 4), $more->__invoke(5), call_user_func($more, 6), call_user_func_array($more, ['first' => 1, 'second' => 9]), "\n";
$strings = strlen(...);
$method = $shape->reader(...);
echo $strings('four'), apply($method(), 1), "\n";
$steps = function (int $to) use ($shape) {
    for ($i = 0; $i < $to; $i++) {
        yield $i => $shape->reader()($i);
    }
};
foreach ($steps(2) as $key => $value) {
    echo $key, $value, ' ';
}
$fib = function (int $n) use (&$fib) {
    return $n < 2 ? $n : $fib($n - 1) + $fib($n - 2);
};
echo $fib(12), "\n";
try {
    $more();
} catch (ArgumentCountError $e) {
    echo preg_replace('/\{closure:.*\}/U', '{closure}', substr($e->getMessage(), 0, 30)), "\n";
}

// Numbers of objects: a closure is one, and gives its number back.
function numbers(): array
{
    $first = new stdClass();
    $seen = [];
    for ($i = 0; $i < 3; $i++) {
        $closure = fn () => $i;
        $seen[] = spl_object_id($closure) - spl_object_id($first);
        $object = new stdClass();
        $seen[] = spl_object_id($object) - spl_object_id($first);
        $seen[] = $closure();
    }

    return $seen;
}
echo implode(' ', numbers()), "\n";

// A long loop in a closure, and one that leaves in its middle.
$long = function (int $rounds, string $mark) use ($list) {
    $sum = 0;
    $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        $sum += $list[$i % 4];
        if ($i % 50000 === 1) {
            $text .= $mark . $i;
            $text .= $nothing ?? '-';
        }
    }

    return $sum . $text;
};
echo $long(200000, 'm'), "\n";
