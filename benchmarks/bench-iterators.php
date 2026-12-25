<?php
// foreach over every kind of iterator.
// Give a case name to measure that kind in isolation.
final class Counter implements Iterator
{
    private int $number = 0;

    public function __construct(private int $count) {}

    public function current(): int { return $this->number; }
    public function key(): int { return $this->number; }
    public function next(): void { ++$this->number; }
    public function rewind(): void { $this->number = 0; }
    public function valid(): bool { return $this->number < $this->count; }
}

final class Rows implements IteratorAggregate
{
    public function __construct(private array $rows, private bool $lazy) {}

    public function getIterator(): Iterator
    {
        return $this->lazy ? $this->each() : new ArrayIterator($this->rows);
    }

    private function each(): Generator
    {
        yield from $this->rows;
    }
}

function numbers(int $count): Generator
{
    for ($number = 0; $number < $count; ++$number) {
        yield $number;
    }
}

function doubled(iterable $source): Generator
{
    foreach ($source as $key => $number) {
        yield $key => $number * 2;
    }
}

function sum(iterable $source): int
{
    $sum = 0;
    foreach ($source as $number) {
        $sum += $number;
    }
    return $sum;
}

function sum_with_keys(iterable $source): int
{
    $sum = 0;
    foreach ($source as $key => $number) {
        $sum += $key + $number;
    }
    return $sum;
}

function sum_by_reference(array $source): int
{
    $sum = 0;
    foreach ($source as &$number) {
        $sum += ++$number;
    }
    return $sum;
}

function count_objects(int $count): int
{
    $storage = new SplObjectStorage();
    for ($number = 0; $number < $count; ++$number) {
        $storage[new stdClass()] = $number;
    }
    $sum = 0;
    foreach ($storage as $position => $object) {
        $sum += $position;
    }
    return $sum;
}

function both(callable $source): int
{
    return sum($source()) + sum_with_keys($source());
}

$count = 200000;
$list = range(1, $count);
$cases = [
    'array' => static fn() => both(static fn() => $list),
    'by-reference' => static fn() => sum_by_reference($list),
    'generator' => static fn() => both(static fn() => numbers($count)),
    'nested-generator' => static fn() => both(static fn() => doubled(doubled($list))),
    'iterator-class' => static fn() => both(static fn() => new Counter($count)),
    'aggregate' => static fn() => both(static fn() => new Rows($list, false)),
    'aggregate-generator' => static fn() => both(static fn() => new Rows($list, true)),
    'array-iterator' => static fn() => both(static fn() => new ArrayIterator($list)),
    'array-object' => static fn() => both(static fn() => new ArrayObject($list)),
    'fixed-array' => static fn() => both(static fn() => SplFixedArray::fromArray($list)),
    'linked-list' => static function () use ($list) {
        $linked = new SplDoublyLinkedList();
        foreach ($list as $number) {
            $linked->push($number);
        }
        return both(static fn() => $linked);
    },
    'object-storage' => static fn() => count_objects($count),
    'wrapped' => static fn() => both(static fn() => new LimitIterator(new IteratorIterator(new ArrayIterator($list)), 0, $count)),
];
foreach ($cases as $case => $run) {
    if (!isset($argv[1]) || $argv[1] === $case) {
        echo $case, ' ', $run(), PHP_EOL;
    }
}
