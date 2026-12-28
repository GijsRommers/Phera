<?php
declare(strict_types=1);

namespace Training\Planning;

use ArrayObject;

/**
 * The people who work, by name, with the minutes they still have.
 *
 * @extends ArrayObject<string, int>
 */
final class Team extends ArrayObject
{
    private static ?self $everybody = null;
    private array $colours = [];

    /** @param array<string, int> $hours */
    public static function of(array $hours): self
    {
        return new self(array_map(static fn(int $hours): int => $hours * 60, $hours));
    }

    public static function everybody(): self
    {
        return self::$everybody ??= self::of(['Ann' => 30, 'Bo' => 24, 'Cé' => 38, 'Dirk' => 12]);
    }

    public function offsetGet(mixed $name): int
    {
        return parent::offsetGet($name);
    }

    public function colour(string $name): string
    {
        return $this->colours[$name] ??= '#' . substr(md5($name), 0, 6);
    }

    public function share(string $name): float
    {
        return round(self::plain($this[$name]) / max(1, array_sum($this->getArrayCopy())) * 100, 1);
    }

    /** A value, or what the function gives that stands for it. */
    public static function plain(mixed $value): mixed
    {
        return $value instanceof \Closure ? $value() : $value;
    }
}
