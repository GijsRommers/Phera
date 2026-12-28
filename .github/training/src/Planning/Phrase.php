<?php
declare(strict_types=1);

namespace Training\Planning;

use Stringable;

/** A text that never changes: each step makes a new one. */
final class Phrase implements Stringable
{
    private function __construct(private readonly string $text) {}

    public static function of(string|Stringable $text): self
    {
        return new self((string) $text);
    }

    public function length(): int
    {
        return mb_strlen($this->text);
    }

    public function part(int $start, ?int $length = null): self
    {
        return new self(mb_substr($this->text, $start, $length));
    }

    public function before(string $mark): self
    {
        $at = mb_strpos($this->text, $mark);
        return $at === false ? $this : $this->part(0, $at);
    }

    public function after(string $mark): self
    {
        $at = mb_strpos($this->text, $mark);
        return $at === false ? $this : $this->part($at + mb_strlen($mark));
    }

    public function upper(): self
    {
        return new self(mb_strtoupper($this->text));
    }

    public function lower(): self
    {
        return new self(mb_strtolower($this->text));
    }

    public function first(): self
    {
        return new self(mb_strtoupper(mb_substr($this->text, 0, 1)) . mb_substr($this->text, 1));
    }

    public function plus(string|int|Stringable ...$more): self
    {
        return new self($this->text . implode('', $more));
    }

    public function wide(int $width, string $with = ' '): self
    {
        $missing = $width - $this->length();
        return $missing > 0 ? $this->plus(str_repeat($with, $missing)) : $this->part(0, $width);
    }

    public function swap(array $pairs): self
    {
        return new self(str_replace(array_keys($pairs), array_values($pairs), $this->text));
    }

    public function when(bool $test, callable $then, ?callable $else = null): self
    {
        return $test ? $then($this) : ($else === null ? $this : $else($this));
    }

    /** @return list<string> */
    public function words(): array
    {
        return array_values(array_filter(explode(' ', $this->text), 'strlen'));
    }

    public function has(string ...$parts): bool
    {
        foreach ($parts as $part) {
            if ($part !== '' && str_contains($this->text, $part)) {
                return true;
            }
        }
        return false;
    }

    public function __toString(): string
    {
        return $this->text;
    }
}
