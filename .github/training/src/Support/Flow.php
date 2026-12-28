<?php
declare(strict_types=1);

namespace Training\Support;

use Closure;
use Generator;
use IteratorAggregate;
use Traversable;

/** A sequence that is worked out while it is read. */
final class Flow implements IteratorAggregate
{
    public function __construct(private readonly Closure $source) {}

    public static function from(iterable $items): self
    {
        return new self(static function () use ($items): Generator {
            yield from $items;
        });
    }

    public static function numbers(int $from = 1, int $step = 1): self
    {
        return new self(static function () use ($from, $step): Generator {
            for ($number = $from; ; $number += $step) {
                yield $number;
            }
        });
    }

    public function map(callable $callback): self
    {
        return new self(function () use ($callback): Generator {
            foreach ($this as $key => $value) {
                yield $key => $callback($value, $key);
            }
        });
    }

    public function filter(callable $callback): self
    {
        return new self(function () use ($callback): Generator {
            foreach ($this as $key => $value) {
                if ($callback($value, $key)) {
                    yield $key => $value;
                }
            }
        });
    }

    public function take(int $limit): self
    {
        return new self(function () use ($limit): Generator {
            foreach ($this as $key => $value) {
                if ($limit-- <= 0) {
                    return;
                }
                yield $key => $value;
            }
        });
    }

    public function chunks(int $size): self
    {
        return new self(function () use ($size): Generator {
            $chunk = [];
            foreach ($this as $value) {
                $chunk[] = $value;
                if (count($chunk) === $size) {
                    yield $chunk;
                    $chunk = [];
                }
            }
            if ($chunk !== []) {
                yield $chunk;
            }
        });
    }

    public function getIterator(): Traversable
    {
        return ($this->source)();
    }
}
