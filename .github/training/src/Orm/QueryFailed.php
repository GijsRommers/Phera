<?php
declare(strict_types=1);

namespace Training\Orm;

use PDOException;
use RuntimeException;

final class QueryFailed extends RuntimeException
{
    public function __construct(public readonly string $sql, public readonly array $values, PDOException $cause)
    {
        $shown = array_map(static fn(mixed $value): string => is_string($value) ? "'$value'" : var_export($value, true), $values);
        parent::__construct(sprintf('%s (%s; values: %s)', $cause->getMessage(), $sql, implode(', ', $shown)), 0, $cause);
    }
}
