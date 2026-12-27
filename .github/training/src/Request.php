<?php
declare(strict_types=1);

namespace Training;

final class Request
{
    public array $attributes = [];

    public function __construct(
        public readonly string $method,
        public readonly string $path,
        private readonly array $query,
    ) {}

    public function integer(string $key, int $default): int
    {
        $value = filter_var($this->query[$key] ?? null, FILTER_VALIDATE_INT);
        return is_int($value) ? $value : $default;
    }

    public function with(string $name, mixed $value): static
    {
        $copy = clone $this;
        $copy->attributes[$name] = $value;
        return $copy;
    }
}
