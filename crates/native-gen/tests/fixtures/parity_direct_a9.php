<?php
// A9 lowering: static locals in direct forms, BindStatic / DynamicMethodCall /
// SendSpread in canonical bodies, natives that only the canonical body runs,
// and the shapes of Carbon's Date::get / Date::__get.

namespace A9;

final class Unit
{
    public static function toName(string $name): string
    {
        return $name === 'yr' ? 'year' : $name;
    }
}

class Stamp
{
    public array $parts = ['Y' => 2026, 'n' => 12, 'j' => 7, 'G' => 9, 'D' => 'Mon'];
    public int $reads = 0;

    public function rawFormat(string $format): mixed
    {
        return $this->parts[$format] ?? '?';
    }

    // Two read-only statics, a switch over `true`, a call only some names
    // reach and a handler: Carbon's Date::get.
    public function get(string $name): mixed
    {
        static $localized = [
            'localeMonth' => 'MMMM',
            'shortLocaleMonth' => 'MMM',
        ];

        $name = Unit::toName($name);

        if (isset($localized[$name])) {
            return $this->isoFormat($localized[$name]);
        }

        static $formats = [
            'year' => 'Y',
            'month' => 'n',
            'day' => 'j',
            'hour' => 'G',
            'dayName' => 'D',
        ];

        switch (true) {
            case isset($formats[$name]):
                $value = $this->rawFormat($formats[$name]);

                return is_numeric($value) ? (int) $value : $value;
            case $name === 'noon':
                return $this->rawFormat('G') >= 12;
            case $name === 'boom':
                try {
                    throw new \RuntimeException('boom inside get');
                } catch (\RuntimeException $e) {
                    return 'caught ' . $e->getMessage() . ' @' . $e->getLine();
                }
        }

        throw new \InvalidArgumentException("Unknown getter '$name'");
    }

    public function __get(string $name): mixed
    {
        return $this->get($name);
    }

    public function isoFormat(string $format, string ...$extra): string
    {
        $this->reads++;
        return "iso($format)" . implode(',', $extra);
    }

    // `$this->$method(...$args)`: Carbon's isoFormat replacements.
    public function call(string $method, array $args): mixed
    {
        return $this->$method(...$args);
    }

    public function pad(string $unit, int $length = 2): string
    {
        return str_pad((string) $this->get($unit), $length, '0', STR_PAD_LEFT);
    }
}

// A static the function writes: no direct form, the canonical body binds it.
function counter(): int
{
    static $count = 0;
    $count++;
    return $count;
}

// A read-only static whose initializer runs once; later calls read it.
function table(string $key): int
{
    static $table = ['a' => 1, 'b' => 2, 'c' => 3];
    return $table[$key] ?? -1;
}

// Initialized by a recursive call while the outer initializer runs.
function recursive_static(int $depth): string
{
    static $seen = null;
    if ($depth > 0) {
        return recursive_static($depth - 1) . '<' . $depth;
    }
    return 'base';
}

// A native that is not pure: only the canonical body runs it.
function normalize(string $tz): string
{
    $tz = preg_replace('/^\s*([+-]\d+)(\d{2})\s*$/', '$1:$2', $tz);
    // Every path runs the native: no direct form, nothing to turn off.

    return $tz;
}

function spread_sum(int ...$values): int
{
    return array_sum($values);
}

function spread(array $values): int
{
    return spread_sum(...$values);
}

class Forwarder
{
    public function __call(string $name, array $arguments): string
    {
        return $name . '(' . implode(',', $arguments) . ')';
    }

    public function viaDynamic(string $name, array $args): string
    {
        return $this->$name(...$args);
    }

    private function secret(int $a, int $b): string
    {
        return "secret $a+$b";
    }

    public function callSecret(array $args): string
    {
        $name = 'secret';
        return $this->$name(...$args);
    }
}

function run(): void
{
    $stamp = new Stamp();
    // The first calls initialize both statics (the direct form restarts).
    foreach (['year', 'yr', 'month', 'day', 'hour', 'dayName', 'localeMonth', 'shortLocaleMonth', 'noon', 'boom'] as $name) {
        var_dump($stamp->get($name));
    }
    $total = 0;
    for ($i = 0; $i < 300; $i++) {
        $total += $stamp->year + $stamp->month + $stamp->get('day');
    }
    echo $total, "\n";
    echo $stamp->pad('month', 4), ' ', $stamp->pad('dayName', 5), "\n";
    try {
        $stamp->get('nope');
    } catch (\InvalidArgumentException $e) {
        echo get_class($e), ': ', $e->getMessage(), ' line ', $e->getLine(), "\n";
        foreach ($e->getTrace() as $frame) {
            echo '  ', $frame['function'], ':', $frame['line'] ?? '-', "\n";
        }
    }
    echo $stamp->reads, "\n";

    echo counter(), counter(), counter(), "\n";
    $sum = 0;
    for ($i = 0; $i < 200; $i++) {
        $sum += table('a') + table('c') + table('zz');
    }
    echo $sum, "\n";
    echo recursive_static(3), ' ', recursive_static(1), "\n";
    for ($i = 0; $i < 3; $i++) {
        echo normalize('+0530'), ' ', normalize('UTC'), "\n";
    }

    echo spread([1, 2, 3]), ' ', spread([]), ' ', spread(range(1, 10)), "\n";
    echo $stamp->call('isoFormat', ['LL', 'x', 'y']), ' ', $stamp->call('rawFormat', ['Y']), "\n";
    try {
        spread(['a' => 1, 'b' => 2]);
        echo "named spread ok\n";
    } catch (\Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    try {
        echo spread([1, 'two']), "\n";
    } catch (\TypeError $e) {
        echo 'TypeError: ', $e->getMessage(), "\n";
    }
    $forwarder = new Forwarder();
    echo $forwarder->viaDynamic('missing', [1, 2]), ' ', $forwarder->callSecret([4, 5]), "\n";
    try {
        $stamp->call('nothing', []);
    } catch (\Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    $reference = [7];
    echo $stamp->call('rawFormat', $reference), "\n";
}

run();
echo "done\n";
