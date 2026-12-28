<?php
declare(strict_types=1);

namespace Training\Planning;

/**
 * Work of some minutes for one person.
 *
 * @property-read string $clock
 * @property-read string $length
 */
class Job
{
    public ?string $person = null;
    public int $start = 0;
    public int $end = 0;
    protected array $marks = [];
    private array $extra = ['colour' => 'grey', 'place' => null];

    final public function __construct(public readonly int $number, protected string $title, public readonly int $minutes, public readonly array $only = [])
    {
        $this->boot();
    }

    protected function boot(): void {}

    public function title(): string
    {
        return $this->title;
    }

    public function given(string $person): static
    {
        $this->person = $person;
        return $this;
    }

    public function mark(string ...$marks): static
    {
        $this->marks = array_unique([...$this->marks, ...$marks]);
        return $this;
    }

    public function marks(): array
    {
        return $this->marks;
    }

    public function is(string $mark): bool
    {
        return in_array($mark, $this->marks(), true);
    }

    public function meets(self $other): bool
    {
        return $this->person === $other->person && $this->start < $other->end && $other->start < $this->end;
    }

    /** `clock` and `length` are worked out; other names are extras. */
    public function __get(string $name): mixed
    {
        $method = 'show' . ucfirst($name);
        return method_exists($this, $method) ? $this->$method() : $this->extra[$name] ?? null;
    }

    public function __isset(string $name): bool
    {
        return isset($this->extra[$name]) || method_exists($this, 'show' . ucfirst($name));
    }

    public function __set(string $name, mixed $value): void
    {
        $this->extra[$name] = $value;
    }

    public function __unset(string $name): void
    {
        unset($this->extra[$name]);
    }

    protected function showClock(): string
    {
        return sprintf('%02d:%02d', intdiv($this->start, 60), $this->start % 60);
    }

    protected function showLength(): string
    {
        [$hours, $minutes] = [intdiv($this->minutes, 60), $this->minutes % 60];
        return trim(($hours > 0 ? "{$hours}h " : '') . ($minutes > 0 ? "{$minutes}m" : ''));
    }
}
