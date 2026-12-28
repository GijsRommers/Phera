<?php
declare(strict_types=1);

namespace Training\Shop;

enum State: string
{
    case Open = 'open';
    case Paid = 'paid';
    case Sent = 'sent';
    case Closed = 'closed';

    public const State START = self::Open;

    /** @return list<self> */
    public function next(): array
    {
        return match ($this) {
            self::Open => [self::Paid, self::Closed],
            self::Paid => [self::Sent],
            self::Sent => [self::Closed],
            self::Closed => [],
        };
    }

    public function label(): string
    {
        return ucfirst($this->value);
    }

    /** @return array<string, string> */
    public static function labels(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(static fn(self $state): string => $state->label(), self::cases()));
    }
}
