<?php
declare(strict_types=1);

namespace Training\Validation;

final class Wrong extends \DomainException
{
    /** @param array<string, list<string>> $problems */
    public function __construct(public readonly array $problems)
    {
        $count = array_sum(array_map(count(...), $problems));
        parent::__construct(reset($problems)[0] . ($count > 1 ? sprintf(' (and %d more)', $count - 1) : ''));
    }
}
