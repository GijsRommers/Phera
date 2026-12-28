<?php
declare(strict_types=1);

namespace Training\Planning;

use ArrayObject;

/** Choices with defaults, which may be functions of the other choices. */
final class Options extends ArrayObject
{
    private int $reads = 0;

    public function __construct(array $given, array $defaults = [], private readonly bool $strict = true)
    {
        if ($strict && ($unknown = array_diff_key($given, $defaults)) !== []) {
            throw new \InvalidArgumentException('Unknown: ' . implode(', ', array_keys($unknown)));
        }
        $given += $defaults;
        parent::__construct($given, self::ARRAY_AS_PROPS);
    }

    public function offsetGet(mixed $key): mixed
    {
        $value = parent::offsetGet($key);
        if ($value instanceof \Closure) {
            parent::offsetSet($key, $value = $value($this));
        }
        $this->reads++;
        return $value;
    }

    public function offsetExists(mixed $key): bool
    {
        return parent::offsetExists($key);
    }

    public function reads(): int
    {
        return $this->reads;
    }

    public function only(string ...$keys): array
    {
        return array_intersect_key($this->getArrayCopy(), array_flip($keys));
    }
}
