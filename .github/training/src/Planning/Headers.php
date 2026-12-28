<?php
declare(strict_types=1);

namespace Training\Planning;

use ArrayIterator;

/** Names without case, each with several values. */
final class Headers extends ArrayIterator
{
    public function offsetGet(mixed $key): mixed
    {
        return parent::offsetGet(strtolower($key));
    }

    public function offsetExists(mixed $key): bool
    {
        return parent::offsetExists(strtolower($key));
    }

    public function offsetSet(mixed $key, mixed $value): void
    {
        parent::offsetSet(strtolower($key), (array) $value);
    }

    public function line(string $key): string
    {
        return isset($this[$key]) ? implode(', ', $this[$key]) : '';
    }
}
