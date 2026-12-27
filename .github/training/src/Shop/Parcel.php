<?php
declare(strict_types=1);

namespace Training\Shop;

use DateTimeImmutable;

final class Parcel
{
    public function __construct(
        #[Shown(order: 1)] public readonly int $number,
        #[Shown(order: 2)] public readonly string $to,
        #[Shown(as: 'phase', order: 3)] public readonly State $state = State::Open,
        #[Shown(groups: ['all', 'planning'])] public readonly ?DateTimeImmutable $leavesOn = null,
        #[Shown] public readonly float|int $weight = 1,
        /** @var list<Parcel> */
        #[Shown] public array $inside = [],
        public readonly ?self $around = null,
    ) {}

    #[Shown(as: 'heavy', groups: ['planning'])]
    public function isHeavy(): bool
    {
        return $this->weight > 10;
    }

    public function around(self ...$parcels): static
    {
        $copy = clone $this;
        foreach ($parcels as $parcel) {
            $copy->inside[] = new self($parcel->number, $parcel->to, $parcel->state, $parcel->leavesOn, $parcel->weight, $parcel->inside, $copy);
        }
        return $copy;
    }
}
