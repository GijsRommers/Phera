<?php

// Built-in functions and methods that compiled code calls itself.

function sorted(array $items): array
{
    $last = end($items);
    sort($items);
    $first = array_shift($items);
    array_push($items, $last, $first);
    array_splice($items, 1, 1, ['spliced']);

    return $items;
}

function matched(string $text): array
{
    $count = preg_match_all('/(\w)(\d)/', $text, $all, PREG_SET_ORDER);
    preg_match('/nothing/', $text, $none);

    return [$count, $all, $none];
}

function replaced(array|string $subject): array
{
    $result = str_replace(['a', 'b'], ['b', 'c'], $subject, $count);

    return [$result, $count, str_replace(['x'], 'y', 'axb'), strtr('abc', ['a' => '1', 'bc' => '2'])];
}

class Callables
{
    public function open(): void {}

    private function closed(): void {}

    public static function shared(): void {}

    public function ask(mixed $value): bool
    {
        return is_callable($value);
    }
}

class Forwarder
{
    public function __call(string $name, array $arguments): string
    {
        return $name;
    }
}

function callables(mixed $value): bool
{
    return is_callable($value);
}

function filtered(mixed $value): array
{
    return [
        filter_var($value, FILTER_VALIDATE_INT),
        filter_var($value, FILTER_VALIDATE_BOOLEAN, FILTER_NULL_ON_FAILURE),
        filter_var($value, FILTER_VALIDATE_INT, ['options' => ['min_range' => 1, 'max_range' => 9]]),
    ];
}

interface Named {}

trait Marked {}

abstract class Base implements Named
{
    use Marked;
}

final class Leaf extends Base
{
    public ?string $text = null;

    protected int $hidden = 3;

    private array $secret = [1];

    public function list(): array
    {
        return (array) $this;
    }
}

function related(object|string $value): array
{
    return [
        class_exists('Leaf'),
        class_exists('Named'),
        interface_exists('Named'),
        is_subclass_of($value, 'Named'),
        is_a($value, 'Base'),
        is_a($value, 'Base', true),
        method_exists($value, 'list'),
        property_exists($value, 'text'),
        class_implements($value),
        class_uses($value),
        get_parent_class($value),
        function_exists('related'),
        function_exists('RELATED'),
        function_exists('unrelated'),
    ];
}

class Clock extends DateTimeImmutable
{
    public static function at(string $text): static
    {
        return new static($text, new DateTimeZone('UTC'));
    }

    public function format(string $format): string
    {
        return '<' . parent::format($format) . '>';
    }

    public function setTimezone(DateTimeZone $zone): static
    {
        return parent::setTimezone($zone);
    }

    public static function read(string $format, string $text): string
    {
        $made = parent::createFromFormat($format, $text);

        return $made === false ? 'false' : get_class($made);
    }
}

class Bag extends ArrayObject
{
    public function offsetGet(mixed $key): mixed
    {
        return parent::offsetGet($key);
    }

    public function sum(): int
    {
        $total = 0;
        foreach ($this->getArrayCopy() as $value) {
            $total += $value;
        }

        return $total + $this->count() + count($this);
    }
}

function thrown(callable $call): string
{
    try {
        return 'returned ' . var_export($call(), true);
    } catch (Throwable $e) {
        return get_class($e) . ': ' . $e->getMessage() . ' at ' . $e->getLine() . "\n" . $e->getTraceAsString();
    }
}

class Wrong
{
    public function zone(): string
    {
        return (new DateTimeZone('Mars/Phobos'))->getName();
    }

    public function arguments(): string
    {
        return (new DateTimeImmutable('2020-01-01'))->format([]);
    }

    public function missing(): string
    {
        return (new Bag([]))->offsetGet('none') ?? 'null';
    }
}

function widest(int ...$numbers): int
{
    return max(...$numbers);
}

function variadics(array $a, array $b): array
{
    return [array_merge($a, $b, [9]), max(1, 5, 3), min(4, 2), sprintf('%s-%05.1f', 'x', 2.25), array_intersect_key($a, $b)];
}

function digits(string $text): array
{
    return [(int) $text, (float) $text, (string) (int) $text, (bool) $text];
}

echo json_encode(sorted([3, 1, 2])), "\n";
echo json_encode(matched('a1 b2 c')), "\n";
echo json_encode(replaced('aabb')), json_encode(replaced(['k' => 'ab', 'n' => 'zz'])), "\n";

$object = new Callables();
$asked = ['strlen', 'nothing_here', 'Callables::shared', 'Callables::open', [$object, 'open'], [$object, 'closed'], ['Callables', 'shared'], [$object, 'none'], fn () => 1, $object, [new Forwarder(), 'any'], ['Nowhere', 'x'], 12, null];
foreach ($asked as $value) {
    echo (int) callables($value), (int) $object->ask($value);
}
echo "\n";

foreach (['5', ' 7 ', '12', 'yes', 'off', '', 'maybe', 4, 2.5, null, true] as $value) {
    echo json_encode(filtered($value)), "\n";
}

echo json_encode(related(new Leaf())), "\n", json_encode(related('Leaf')), "\n";
foreach ((new Leaf())->list() as $key => $value) {
    echo str_replace("\0", '~', $key), '=', json_encode($value), "\n";
}

$clock = Clock::at('2024-02-29 12:30:45');
echo $clock->format('Y-m-d H:i:s'), ' ', get_class($clock), "\n";
echo $clock->setTimezone(new DateTimeZone('Europe/Brussels'))->format('c T'), "\n";
echo Clock::read('Y-m-d', '2020-01-02'), ' ', Clock::read('Y-m-d', 'nonsense'), "\n";
echo (new Bag([1, 2, 3]))->sum(), ' ', (new Bag(['a' => 4]))->offsetGet('a'), "\n";

$wrong = new Wrong();
echo thrown(fn () => $wrong->zone()), "\n";
echo thrown(fn () => $wrong->arguments()), "\n";
set_error_handler(function (int $level, string $message): bool {
    echo "[$level $message]\n";
    foreach (debug_backtrace() as $frame) {
        echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], ':', $frame['line'] ?? '-', "\n";
    }

    return true;
});
echo thrown(fn () => $wrong->missing()), "\n";
echo widest(3, 9, 4), ' ', json_encode(variadics(['a' => 1, 2], ['a' => 3])), "\n";
foreach (['7', '007', '12345', '-5', '1e2', ' 8', 'x', ''] as $text) {
    echo json_encode(digits($text)), "\n";
}

function padded(string $text, int $width, string $fill, int $side): string
{
    return str_pad($text, $width, $fill, $side);
}

function magnitude(int $n): int|float
{
    return abs($n);
}

function magnitudeOf($n)
{
    return abs($n);
}

function fromBool(bool $flag): float
{
    return (int) $flag + (float) $flag;
}

foreach ([0, -1, -140737488355328, PHP_INT_MIN] as $n) {
    var_dump(magnitude($n), magnitudeOf($n));
}
var_dump(fromBool(true), fromBool(false), magnitudeOf('-3'), magnitudeOf(-2.5));
foreach ([STR_PAD_LEFT, STR_PAD_RIGHT, STR_PAD_BOTH] as $side) {
    echo bin2hex(padded('XY', 5, "a\0", $side)), "\n";
}
echo padded('X', 5, 'long enough', STR_PAD_LEFT), padded('ABCDE', 5, '', 42), "\n";
echo padded('x', 7, '-', STR_PAD_RIGHT), "\n";
echo thrown(fn () => padded('x', 2, '', STR_PAD_LEFT)), "\n";
echo thrown(fn () => padded('x', 2, '0', 42)), "\n";

/** Constants in variables, lent to natives by value and beside an output. */
function lent(string $text): string
{
    $line = 'get,api,ping';
    $pattern = '~^/archive/(\d+)$~';
    $out = '';
    for ($i = 0; $i < 3; ++$i) {
        $parts = explode(',', $line);
        $out .= count($parts) . strlen($line) . implode('/', $parts);
        if (preg_match($pattern, $text, $match)) {
            $out .= $match[1];
        }
        $line = $line . $i;
    }
    if (!preg_match('~(\w+)~', $text, $word)) {
        throw new InvalidArgumentException($text);
    }
    return $out . $word[1] . $line . $pattern;
}

foreach (['/archive/42', 'other', '!'] as $text) {
    echo thrown(fn () => print(lent($text))), "\n";
}

/** Natives that are answered from short strings and numbers. */
function classes(string $c): string
{
    return implode('', array_map(intval(...), [
        ctype_alnum($c), ctype_alpha($c), ctype_digit($c), ctype_lower($c),
        ctype_punct($c), ctype_space($c), ctype_upper($c), ctype_xdigit($c),
    ]));
}

foreach (['a', 'Z9', '7', ' ', "\t\v", '-', '', "\x80", "a\0", 'longer than a word', '0123456789abcdef'] as $text) {
    echo bin2hex($text), ' ', classes($text), "\n";
}

function digit($c): bool
{
    return ctype_digit($c);
}

set_error_handler(function (int $level, string $message, string $file, int $line) {
    echo "[$level] $message line $line\n";
    return true;
});
var_dump(digit('5'), digit(5), digit(256), digit(null), digit([]), digit(1.5));

function parts(string $text, int $start, ?int $length): string
{
    return json_encode([
        substr($text, $start), substr($text, $start, $length), trim($text), ltrim($text), rtrim($text),
        strtolower($text), strtoupper($text),
    ]);
}

foreach (['', 'a', ' aB ', "\n Hello World\0", '   ', 'UPPER', 'lower case'] as $text) {
    foreach ([[0, null], [1, 2], [-3, 2], [2, -1], [9, 1], [-99, 3], [1, -9], [0, 0], [PHP_INT_MIN, PHP_INT_MAX]] as [$start, $length]) {
        echo parts($text, $start, $length), "\n";
    }
}

function places(string $text, string $part, int $from): string
{
    return json_encode([
        strpos($text, $part), str_contains($text, $part), str_starts_with($text, $part),
        str_ends_with($text, $part), strcmp($text, $part), strpos($text, $part, $from),
    ]);
}

foreach ([['', ''], ['abc', ''], ['abcabc', 'bc'], ['abcabc', 'bcd'], ['aab', 'ab'], ['a', 'abc'], ["x\0y", "\0"]] as [$text, $part]) {
    foreach ([0, 1, -1, 3, 99] as $from) {
        echo thrown(fn () => print(places($text, $part, $from))), "\n";
    }
}

function numbers($a, $b): void
{
    var_dump(max($a, $b), min($a, $b));
}

function whole(int|float $a): void
{
    var_dump(floor($a), ceil($a));
}

foreach ([[1, 2], [2, 1], [1.5, 1.5], [-2.5, 0.5], ['10', 9], [PHP_INT_MAX, 1], [[1, 2], [1, 3]]] as [$a, $b]) {
    numbers($a, $b);
}
foreach ([1.5, -1.5, 3, INF, -0.2, 1e300] as $a) {
    whole($a);
}

function most(array $list): int
{
    return max($list) - min($list);
}

function divided(int $a, int $b): int
{
    return intdiv($a, $b);
}

echo most([3, 9, 4]), "\n";
foreach ([[7, 2], [-7, 2], [7, 0], [PHP_INT_MIN, -1], [PHP_INT_MAX, 3]] as [$a, $b]) {
    echo thrown(fn () => print(divided($a, $b))), "\n";
}
echo thrown(fn () => most([])), "\n";
foreach (['A', '', 'AB'] as $c) {
    var_dump(ordinal($c));
}
function ordinal(string $c): int
{
    return ord($c);
}
foreach ([65, 256, -1, 255] as $code) {
    echo bin2hex(character($code)), "\n";
}
function character(int $code): string
{
    return chr($code);
}
restore_error_handler();
