<?php
declare(strict_types=1);

namespace Training\Support;

use BadMethodCallException;
use DateInterval;
use DatePeriod;
use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use JsonSerializable;
use Stringable;

/** A date with names for what applications do with dates: `$moment->plus3Weeks()`. */
final class Moment extends DateTimeImmutable implements JsonSerializable, Stringable
{
    private const array PARTS = ['year' => 'Y', 'month' => 'n', 'day' => 'j', 'hour' => 'G', 'minute' => 'i', 'weekday' => 'N', 'week' => 'W', 'length' => 't'];
    private const array NAMES = [
        'nl' => [
            'January' => 'januari', 'February' => 'februari', 'March' => 'maart', 'April' => 'april', 'May' => 'mei', 'June' => 'juni',
            'July' => 'juli', 'August' => 'augustus', 'September' => 'september', 'October' => 'oktober', 'November' => 'november', 'December' => 'december',
            'Monday' => 'maandag', 'Tuesday' => 'dinsdag', 'Wednesday' => 'woensdag', 'Thursday' => 'donderdag', 'Friday' => 'vrijdag', 'Saturday' => 'zaterdag', 'Sunday' => 'zondag',
        ],
    ];

    public static function at(string|int|DateTimeInterface $time = 'now', string $zone = 'UTC'): self
    {
        return match (true) {
            is_int($time) => new self("@$time")->setTimezone(new DateTimeZone($zone)),
            is_string($time) => new self($time, new DateTimeZone($zone)),
            default => self::createFromInterface($time),
        };
    }

    public static function written(string $format, string $text): ?self
    {
        $moment = self::createFromFormat("!$format", $text, new DateTimeZone('UTC'));
        return $moment === false || (self::getLastErrors()['warning_count'] ?? 0) > 0 ? null : $moment;
    }

    public function __get(string $name): int
    {
        $format = self::PARTS[$name] ?? throw new BadMethodCallException("A moment has no $name");
        return (int) $this->format($format);
    }

    public function __isset(string $name): bool
    {
        return isset(self::PARTS[$name]);
    }

    public function __call(string $name, array $arguments): self
    {
        if (preg_match('/^(plus|minus)(\d*)([A-Z][a-z]+)$/', $name, $part) !== 1) {
            throw new BadMethodCallException("A moment has no $name()");
        }
        $count = $part[2] === '' ? $arguments[0] ?? 1 : (int) $part[2];
        return $this->modify(($part[1] === 'plus' ? '+' : '-') . $count . ' ' . strtolower($part[3]));
    }

    public function midnight(): self
    {
        return $this->setTime(0, 0);
    }

    public function monthStart(): self
    {
        return $this->setDate($this->year, $this->month, 1)->midnight();
    }

    public function isWorkday(): bool
    {
        return $this->weekday < 6;
    }

    /** @return iterable<self> */
    public function until(DateTimeInterface $end, string $step = 'P1D'): iterable
    {
        foreach (new DatePeriod($this, new DateInterval($step), $end) as $day) {
            yield self::at($day);
        }
    }

    /** "in 3 days", "2 hours ago". */
    public function since(DateTimeInterface $other): string
    {
        $gap = $this->diff($other);
        foreach (['y' => 'year', 'm' => 'month', 'd' => 'day', 'h' => 'hour', 'i' => 'minute'] as $field => $word) {
            if ($gap->$field > 0) {
                $text = $gap->$field . ' ' . Words::many($word, $gap->$field);
                return $gap->invert === 1 ? "in $text" : "$text ago";
            }
        }
        return 'now';
    }

    public function say(string $format, string $language): string
    {
        return strtr($this->format($format), self::NAMES[$language] ?? []);
    }

    public function jsonSerialize(): string
    {
        return $this->format(DATE_RFC3339_EXTENDED);
    }

    public function __toString(): string
    {
        return $this->format('Y-m-d H:i:s');
    }
}
