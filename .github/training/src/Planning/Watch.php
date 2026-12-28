<?php
declare(strict_types=1);

namespace Training\Planning;

/** Counts the calls to another object, which it stands for. */
final class Watch
{
    private array $calls = [];

    public function __construct(private readonly object $target) {}

    public static function over(object $target): static
    {
        return new static($target);
    }

    public function target(): object
    {
        return $this->target;
    }

    public function __call(string $name, array $arguments): mixed
    {
        $this->calls[$name] = ($this->calls[$name] ?? 0) + 1;
        $result = $this->target->$name(...$arguments);
        return $result === $this->target ? $this : $result;
    }

    public function __get(string $name): mixed
    {
        return $this->target->{$name};
    }

    public function calls(?string $name = null): array|int
    {
        return $name === null ? $this->calls : $this->calls[$name] ?? 0;
    }
}
