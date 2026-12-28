<?php
declare(strict_types=1);

namespace Training\Orm;

use Attribute;

/** How a field of a record is stored, and what it is in PHP. */
#[Attribute(Attribute::TARGET_CLASS | Attribute::IS_REPEATABLE)]
final class Kind
{
    public function __construct(public readonly string $field, public readonly string $type, public readonly ?string $enum = null) {}
}
