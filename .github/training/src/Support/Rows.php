<?php
declare(strict_types=1);

namespace Training\Support;

use ArrayAccess;
use BackedEnum;
use Closure;
use Countable;
use Iterator;
use IteratorAggregate;
use JsonSerializable;
use Stringable;

/** A table of arrays or objects in memory. */
class Rows implements ArrayAccess, Countable, IteratorAggregate, JsonSerializable
{
    use Added;

    /** @param array<int|string, mixed> $rows */
    final public function __construct(protected array $rows = []) {}

    public static function read(iterable $rows): static
    {
        return new static(is_array($rows) ? $rows : iterator_to_array($rows));
    }

    /** One field of a row, by name or worked out. */
    protected static function field(mixed $row, string|Closure $field): mixed
    {
        if ($field instanceof Closure) {
            return $field($row);
        }
        return is_array($row) || $row instanceof ArrayAccess ? $row[$field] ?? null : $row->$field ?? null;
    }

    protected static function key(mixed $value): int|string
    {
        return match (true) {
            is_int($value), is_string($value) => $value,
            $value instanceof BackedEnum => $value->value,
            $value instanceof Stringable => (string) $value,
            is_bool($value) => $value ? 'yes' : 'no',
            default => json_encode($value),
        };
    }

    public function each(callable $action): static
    {
        foreach ($this->rows as $key => $row) {
            $action($row, $key);
        }
        return $this;
    }

    public function change(callable $change): static
    {
        $rows = [];
        foreach ($this->rows as $key => $row) {
            $rows[$key] = $change($row, $key);
        }
        return new static($rows);
    }

    public function keep(callable $test): static
    {
        return new static(array_filter($this->rows, $test));
    }

    public function drop(callable $test): static
    {
        return $this->keep(static fn(mixed $row): bool => !$test($row));
    }

    /** `with(['paid' => true, 'total' => static fn($t) => $t > 10])` */
    public function with(array $conditions): static
    {
        $rows = $this->rows;
        foreach ($conditions as $field => $wanted) {
            foreach ($rows as $key => $row) {
                $value = self::field($row, $field);
                if ($wanted instanceof Closure ? !$wanted($value) : (is_array($wanted) ? !in_array($value, $wanted, true) : $value !== $wanted)) {
                    unset($rows[$key]);
                }
            }
        }
        return new static($rows);
    }

    /** @return array<int|string, static> */
    public function by(string|Closure $field): array
    {
        $groups = [];
        foreach ($this->rows as $row) {
            $groups[self::key(self::field($row, $field))][] = $row;
        }
        return array_map(static fn(array $rows): static => new static($rows), $groups);
    }

    public function indexed(string|Closure $field): static
    {
        $rows = [];
        foreach ($this->rows as $row) {
            $rows[self::key(self::field($row, $field))] = $row;
        }
        return new static($rows);
    }

    /** `ordered('name', '-total')`: by several fields, `-` for the highest first. */
    public function ordered(string ...$fields): static
    {
        $rows = $this->rows;
        usort($rows, static function (mixed $a, mixed $b) use ($fields): int {
            foreach ($fields as $field) {
                $down = $field[0] === '-';
                $name = $down ? substr($field, 1) : $field;
                $order = self::field($a, $name) <=> self::field($b, $name);
                if ($order !== 0) {
                    return $down ? -$order : $order;
                }
            }
            return 0;
        });
        return new static($rows);
    }

    /** @return list<mixed> */
    public function column(string|Closure $field): array
    {
        $values = [];
        foreach ($this->rows as $row) {
            $values[] = self::field($row, $field);
        }
        return $values;
    }

    /** @return list<int|string> */
    public function distinct(string|Closure $field): array
    {
        return array_keys(array_flip(array_map(self::key(...), $this->column($field))));
    }

    public function total(string|Closure $field): int|float
    {
        return array_sum($this->column($field));
    }

    public function fold(callable $step, mixed $start): mixed
    {
        return array_reduce($this->rows, $step, $start);
    }

    public function find(callable $test): mixed
    {
        return array_find($this->rows, $test);
    }

    public function first(): mixed
    {
        return $this->rows === [] ? null : $this->rows[array_key_first($this->rows)];
    }

    /** @return iterable<int, static> */
    public function pages(int $size): iterable
    {
        foreach (array_chunk($this->rows, $size, true) as $number => $rows) {
            yield $number + 1 => new static($rows);
        }
    }

    public function plus(iterable $more): static
    {
        return new static([...array_values($this->rows), ...$more]);
    }

    public function toArray(): array
    {
        return $this->rows;
    }

    public function jsonSerialize(): array
    {
        return array_is_list($this->rows) ? $this->rows : ['keys' => array_keys($this->rows), 'rows' => array_values($this->rows)];
    }

    public function getIterator(): Iterator
    {
        yield from $this->rows;
    }

    public function count(): int
    {
        return count($this->rows);
    }

    public function offsetExists(mixed $offset): bool
    {
        return isset($this->rows[$offset]);
    }

    public function offsetGet(mixed $offset): mixed
    {
        return $this->rows[$offset] ?? null;
    }

    public function offsetSet(mixed $offset, mixed $value): void
    {
        $offset === null ? $this->rows[] = $value : $this->rows[$offset] = $value;
    }

    public function offsetUnset(mixed $offset): void
    {
        unset($this->rows[$offset]);
    }
}
