<?php
declare(strict_types=1);

namespace Training\Shop;

use Attribute;

/** How a property is shown to another program. */
#[Attribute(Attribute::TARGET_PROPERTY | Attribute::TARGET_METHOD)]
final readonly class Shown
{
    /** @param list<string> $groups */
    public function __construct(public ?string $as = null, public array $groups = ['all'], public int $order = 0) {}
}
