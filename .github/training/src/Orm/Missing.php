<?php
declare(strict_types=1);

namespace Training\Orm;

use Training\NotFound;

final class Missing extends \OutOfBoundsException
{
    public function __construct(string $record, int $id)
    {
        $name = substr(strrchr($record, '\\') ?: "\\$record", 1);
        parent::__construct("No $name with number $id", 404, new NotFound($record));
    }
}
