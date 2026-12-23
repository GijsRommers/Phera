<?php
// The last arguments of a variadic function, collected by compiled callers.

final class Loud
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "-{$this->name} "; }
}

class Kinds
{
    const LIMIT = 9;
    const NAME = 'nine';
    const RATIO = 3;

    public function __construct(private int $kind, int ...$rest)
    {
        $this->kind += count($rest);
    }
    public function is(int ...$kinds): bool
    {
        return in_array($this->kind, $kinds, true);
    }
    public function any(string $first = 'none', int|string ...$more): string
    {
        return $first . ':' . count($more) . ':' . implode(',', $more);
    }
    public static function of(self ...$all): int
    {
        $sum = 0;
        foreach ($all as $one) {
            $sum += $one->kind;
        }
        return $sum;
    }
    public function limited(int $n, int $limit = self::LIMIT, float $ratio = self::RATIO): string
    {
        return var_export($n < $limit, true) . var_export($ratio, true);
    }
    public function misnamed(int $n, int $limit = self::NAME): int
    {
        return $n + $limit;
    }
}

function fails(string $why, mixed ...$with): never
{
    throw new LogicException($why . count($with));
}
function traced(int $a, mixed ...$with): array
{
    return array_map(
        fn(array $frame) => $frame['function'] . json_encode($frame['args']),
        array_slice(debug_backtrace(), 0, 2),
    );
}
function through(int $a, mixed ...$with): array
{
    return traced($a + 1, ...$with);
}
function shifted(mixed ...$with): string
{
    $first = array_shift($with);
    $with[] = $first;
    return json_encode($with) . json_encode(debug_backtrace()[0]['args']);
}
function counted(mixed ...$with): string
{
    return func_num_args() . json_encode(func_get_args());
}
function floats(float ...$with): string
{
    return json_encode($with, JSON_PRESERVE_ZERO_FRACTION);
}
function changes(int $by, int &...$all): void
{
    foreach ($all as &$one) {
        $one += $by;
    }
}
function warns(mixed ...$with): int
{
    return count($with) + (int) $missing;
}
function keeps(object ...$objects): object
{
    return $objects[count($objects) - 1];
}
function lists(array ...$lists): array
{
    $lists[0][] = 'more';
    return $lists;
}
function checked(int $n): string
{
    assert($n >= 0);
    assert($n < 100, 'too large');
    assert($n !== 7, new RangeException('seven'));
    return "ok$n";
}

$handler = function (int $code, string $text): bool {
    echo "[$text]";
    return true;
};
for ($i = 0; $i < 4; $i++) {
    $kind = new Kinds($i, 1, 2);
    echo json_encode([$kind->is(), $kind->is(1), $kind->is(3, 4), $kind->is($i, $i + 2)]), "\n";
    echo $kind->any(), $kind->any("a$i"), $kind->any('b', $i), $kind->any('c', $i, "x$i", 'long text'), "\n";
    echo $kind->any('d', ...['k' => 'v', 'w' => $i]), $kind->any(...['p', 'q', 'r']), "\n";
    echo Kinds::of(), Kinds::of($kind), Kinds::of($kind, new Kinds(5), $kind), "\n";
    echo $kind->limited($i), $kind->limited(5, $i), $kind->limited(1, 2, 7), "\n";
    try {
        echo $kind->misnamed($i);
    } catch (TypeError $e) {
        // The interpreter's message lacks the method and the parameter.
        echo str_contains($e->getMessage(), 'must be of type int, string given') ? 'typed' : 'other', "\n";
    }
    try {
        echo $kind->is('3', '4'), "\n";
        echo $kind->is(1, 'three'), "\n";
    } catch (TypeError $e) {
        echo preg_replace('/, called.*/', '', $e->getMessage()), "\n";
    }
    try {
        fails('no', $i, [$i], "text $i");
    } catch (LogicException $e) {
        echo $e->getMessage(), ' ', explode("\n", $e->getTraceAsString())[0] === '#0 ' . __FILE__ . '(' . $e->getTrace()[0]['line'] . "): fails('no', $i, Array, 'text $i')" ? 'same' : $e->getTraceAsString(), "\n";
    }
    echo json_encode([traced($i), traced($i, 1), traced($i, 1, 'two', [3])]), "\n";
    echo json_encode([through($i), through($i, 1), through($i, 1, 'two', [3])]), "\n";
    echo shifted($i, 'b', 'c'), shifted(1), counted(), counted($i, 'x'), "\n";
    echo floats(), floats(1, 2.5, $i), "\n";
    $a = $i;
    $b = 10;
    changes(5, $a, $b);
    echo $a, ' ', $b, "\n";
    set_error_handler($handler);
    echo warns(), warns($i), warns($i, 2, 3), "\n";
    restore_error_handler();
    $kept = keeps(new Loud("a$i"), new Loud("b$i"), new Loud("c$i"));
    echo 'kept ', $kept->name, ' ';
    $kept = null;
    echo "\n";
    $list = [$i];
    echo json_encode(lists($list, $list)), json_encode($list), "\n";
    foreach ([$i, 50 + $i, 100 + $i, 7, -1] as $n) {
        try {
            echo checked($n), ' ';
        } catch (AssertionError | RangeException $e) {
            echo get_class($e), ':', $e->getMessage(), ' ';
        }
    }
    echo "\n";
}
ini_set('zend.assertions', 0);
echo checked(-5), checked(7), "\n";
ini_set('zend.assertions', 1);
try {
    checked(-5);
} catch (AssertionError $e) {
    echo $e->getMessage(), "\n";
}
