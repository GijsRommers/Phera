<?php
declare(strict_types=1);

namespace Training\Planning;

/** Does something at the latest when nobody holds it any more. */
final class Held
{
    private bool $done = false;

    public function __construct(private ?\Closure $end, private array $with = []) {}

    public static function until(callable $end, mixed ...$with): self
    {
        return new self($end(...), $with);
    }

    public function with(string $name, mixed $value): self
    {
        $this->with[$name] = $value;
        return $this;
    }

    public function end(): mixed
    {
        if ($this->done) {
            return null;
        }
        $this->done = true;
        [$end, $this->end] = [$this->end, null];
        return $end(...$this->with);
    }

    public function forget(): void
    {
        $this->done = true;
    }

    public function __destruct()
    {
        $this->end();
    }
}
