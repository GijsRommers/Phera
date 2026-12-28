<?php
declare(strict_types=1);

namespace Training\Validation;

use Training\Support\Moment;

/** The tests that a form can ask for by name. Each answers what is wrong, or null. */
trait Rules
{
    protected function testText(mixed $value): ?string
    {
        return is_string($value) ? null : 'must be text';
    }

    protected function testWhole(mixed $value): ?string
    {
        return filter_var($value, FILTER_VALIDATE_INT) === false ? 'must be a whole number' : null;
    }

    protected function testNumber(mixed $value): ?string
    {
        return is_numeric($value) ? null : 'must be a number';
    }

    protected function testMail(mixed $value): ?string
    {
        return filter_var($value, FILTER_VALIDATE_EMAIL) === false ? 'must be an e-mail address' : null;
    }

    protected function testLink(mixed $value): ?string
    {
        return filter_var($value, FILTER_VALIDATE_URL) && in_array(parse_url($value, PHP_URL_SCHEME), ['http', 'https'], true) ? null : 'must be a link';
    }

    protected function testMin(mixed $value, string $least): ?string
    {
        return $this->size($value) < (float) $least ? 'must be at least {0}' : null;
    }

    protected function testMax(mixed $value, string $most): ?string
    {
        return $this->size($value) > (float) $most ? 'must be at most {0}' : null;
    }

    protected function testIn(mixed $value, string ...$allowed): ?string
    {
        return in_array((string) $value, $allowed, true) ? null : 'must be one of ' . implode(', ', $allowed);
    }

    protected function testLike(mixed $value, string $pattern): ?string
    {
        return is_string($value) && preg_match("/^(?:$pattern)$/uD", $value) === 1 ? null : 'has the wrong form';
    }

    protected function testDay(mixed $value, string $format = 'Y-m-d'): ?string
    {
        return is_string($value) && Moment::written($format, $value) !== null ? null : 'must be a day';
    }

    protected function testAfter(mixed $value, string $field): ?string
    {
        $other = $this->input[$field] ?? null;
        return $other === null || strtotime((string) $value) > strtotime((string) $other) ? null : 'must be after {0}';
    }

    protected function testSame(mixed $value, string $field): ?string
    {
        return $value === ($this->input[$field] ?? null) ? null : 'must be the same as {0}';
    }

    protected function testList(mixed $value): ?string
    {
        return is_array($value) && array_is_list($value) ? null : 'must be a list';
    }

    private function size(mixed $value): float
    {
        return match (true) {
            is_array($value) => count($value),
            is_int($value), is_float($value), is_numeric($value) => (float) $value,
            default => mb_strlen((string) $value),
        };
    }
}
