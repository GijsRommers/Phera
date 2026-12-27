<?php
declare(strict_types=1);

namespace Training;

use ArrayIterator;
use Countable;
use IteratorAggregate;
use JsonSerializable;
use Traversable;

final class Collection implements Countable, IteratorAggregate, JsonSerializable
{
    public function __construct(private array $items = []) {}

    public function map(callable $callback): self
    {
        $keys = array_keys($this->items);
        return new self(array_combine($keys, array_map($callback, $this->items, $keys)));
    }

    public function filter(callable $callback): self
    {
        return new self(array_filter($this->items, $callback));
    }

    public function sortBy(callable $key): self
    {
        $items = $this->items;
        uasort($items, static fn(mixed $a, mixed $b): int => $key($a) <=> $key($b));
        return new self($items);
    }

    public function keyBy(string $name): self
    {
        $items = [];
        foreach ($this->items as $item) {
            $items[$item[$name]] = $item;
        }
        return new self($items);
    }

    public function pluck(string $name): array
    {
        return array_values(array_unique(array_map(static fn(mixed $item): mixed => $item[$name], $this->items)));
    }

    public function get(int|string $key): mixed
    {
        return $this->items[$key] ?? null;
    }

    public function values(): self
    {
        return new self(array_values($this->items));
    }

    public function count(): int
    {
        return count($this->items);
    }

    public function getIterator(): Traversable
    {
        return new ArrayIterator($this->items);
    }

    public function jsonSerialize(): array
    {
        return $this->items;
    }
}
