<?php
// What needs no PHP code to run is done without leaving compiled code.

final class Name
{
    public function __construct(private string $text) {}
    public function __toString(): string { return $this->text; }
}

class Loud
{
    public function __toString(): string
    {
        foreach (debug_backtrace() as $frame) {
            echo $frame['function'], ':', $frame['line'] ?? '-', ' ';
        }
        return 'loud';
    }
}

class Failing
{
    public function __toString(): string { throw new LogicException('no text'); }
}

class ParserFailure extends RuntimeException
{
    public function __construct(string $message, private int $offset)
    {
        parent::__construct($message, 7);
    }
    public function offset(): int { return $this->offset; }
}

abstract class Machine
{
    protected $value;
    protected array $stack = [];
    protected array $table = ['a' => ['x' => 1, 'y' => 2]];
    public ?array $other = null;
    protected array $steps = [];
    public int $count = 0;
    public readonly array $fixed;

    public function run(int $rounds): int
    {
        $sum = 0;
        for ($i = 0; $i < $rounds; $i++) {
            $this->stack[] = $i;
            $this->stack[] = [$i];
            $this->steps[$i % 3]($this, count($this->stack));
            $sum += is_array($this->value) ? count($this->value) : (int) $this->value;
        }
        return $sum;
    }
}

final class Reducer extends Machine
{
    public function __construct()
    {
        $this->fixed = [3, 1, 2];
        $this->steps = [
            static function ($self, $at) { $self->value = $self->stack[$at - (2 - 1)]; },
            static function ($self, $at) { $self->value = $self->stack[$at - 2]; },
            static function ($self, $at) {
                $self->stack[$at - (2 - 1)][] = $self->stack[$at - 2];
                $self->value = $self->stack[$at - (2 - 1)];
            },
        ];
    }

    public function pop(): mixed { return array_pop($this->stack); }
    public function push($value): int { return array_push($this->stack, $value, $value); }
    public function shift(): mixed { return array_shift($this->stack); }
    public function last(): mixed { return end($this->stack); }
    public function depth(): int { return count($this->stack); }

    public function nested(int $i): int
    {
        array_push($this->table['b'], $i);
        $this->table['a']['z'] = $i;
        unset($this->table['a']['z']);
        unset($this->table['none']['deep']);
        $rows = &$this->table['a'];
        $rows['x']++;
        unset($rows);
        return count($this->table['b']) + $this->table['a']['x'];
    }

    public function ready(): void { $this->table['b'] = []; }

    public function bind(Machine $to): void
    {
        $to->other = &$this->table;
        $this->table['bound'] = 1;
        unset($to->other);
    }

    public function sorted(array $of): string
    {
        usort($of, static fn ($a, $b) => $b <=> $a);
        return implode(',', $of);
    }

    public function broken(): void { sort($this->fixed); }
    public function wrong(): void { array_pop($this->count); }
}

function quoted($name): string { return '<' . $name . '>'; }
function both($a, $b): string { return $a . $b; }
function added(string $text, $name): string { $text .= $name; return $text; }
function text($name): string { return (string) $name; }
function lines($a): string
{
    return 'x'
        . $a
        . 'y';
}

function match_all(string $pattern, string $text, int $offset): array
{
    if (preg_match($pattern, $text, $found, PREG_OFFSET_CAPTURE, $offset) === 1) {
        return $found[0];
    }
    return [];
}

function lengths($a, $b): int { return strlen($a) + strlen($b); }
function padded($n): string { return str_pad($n, 5, '0', STR_PAD_LEFT); }
function exported($value): string { return var_export($value, true); }
function replaced($text) { return str_replace(['a', 'b'], ['1', '2'], $text); }

function fail(string $text, int $at): never { throw new ParserFailure($text, $at); }

function caught(int $i): string
{
    try {
        fail("bad $i", $i);
    } catch (ParserFailure $e) {
        return $e->getMessage() . '/' . $e->getCode() . '/' . $e->offset() . '@' . $e->getLine()
            . '/' . count($e->getTrace());
    }
}

// The interpreter runs a function with a `finally`, here for compiled code.
function grown($text, $object): string
{
    try {
        $text .= $object;
        $text .= $object;
        return $text;
    } finally {
        $text = null;
    }
}
function ahead($text, $object): string
{
    try {
        $text = $object . $text;
        return $text . $object;
    } finally {
        $text = null;
    }
}
function sides($text, $object): string { return grown($text, $object) . '|' . ahead($text, $object); }

function attempt(callable $do): void
{
    try {
        $do();
        echo "fine\n";
    } catch (Throwable $e) {
        echo $e::class, ': ', $e->getMessage(), ' @', $e->getLine(), "\n",
            preg_replace('~/\S*/~', '', $e->getTraceAsString()), "\n";
    }
}

$machine = new Reducer();
echo $machine->run(100), "\n";
$machine->ready();
$total = 0;
for ($i = 0; $i < 90; $i++) {
    $total += $machine->nested($i);
    $machine->push($i);
    $total += count((array) $machine->pop()) + count((array) $machine->shift());
    $total += (int) is_array($machine->last());
}
echo $total, ' ', $machine->depth(), "\n";
$other = new Reducer();
$machine->bind($other);
var_dump(isset($other->other), $machine->nested(1));

$name = new Name('main');
$out = '';
for ($i = 0; $i < 90; $i++) {
    $out = quoted($name) . both($name, $name) . both('a', $name) . both($name, 'b')
        . added('t', $name) . text($name) . lines($name) . quoted($i) . quoted(1.5);
    $out .= caught($i) . lengths('abc', $i) . padded($i) . replaced('cab')
        . implode('|', replaced(['ab', 'bc'])) . (match_all('/a+/', 'baab', $i % 4)[0] ?? '-')
        . exported($i) . exported("it's") . exported(null) . exported($i > 5)
        . $machine->sorted([$i, 5, 50]);
}
echo $out, "\n";

$loud = new Loud();
echo quoted($loud), "\n", both('a', $loud), "\n", both($loud, 'a'), "\n", both($loud, $loud), "\n";
echo added('t', $loud), "\n", text($loud), "\n", lines($loud), "\n";
$failing = new Failing();
attempt(fn () => quoted($failing));
attempt(fn () => both($failing, 'x'));
attempt(fn () => both('x', $failing));
attempt(fn () => added('x', $failing));
attempt(fn () => text($failing));
attempt(fn () => lines($failing));
attempt(fn () => quoted([]));
attempt(fn () => quoted(new stdClass()));
attempt(fn () => $machine->broken());
attempt(fn () => $machine->wrong());
attempt(fn () => lengths(null, 'a'));
attempt(fn () => lengths([], 'a'));
attempt(fn () => replaced(null));
attempt(fn () => padded(new Name('7')));
attempt(fn () => fail('last', 1));
attempt(function () { $machine = new Reducer(); $machine->nested(1); });
foreach ([12, -3, 0, PHP_INT_MIN, '12', '', 'ab', str_repeat('x', 40), 1.5, true, null] as $text) {
    for ($i = 0; $i < 3; $i++) {
        echo sides($text, $name), ' ', sides($text, new Name('')), "\n";
    }
    attempt(fn () => sides($text, $failing));
}
echo sides(12, $loud), "\n";
