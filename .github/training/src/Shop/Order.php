<?php
declare(strict_types=1);

namespace Training\Shop;

use DateTimeInterface;
use Training\Orm\Kind;
use Training\Orm\Record;
use Training\Orm\Relation;
use Training\Orm\Select;
use Training\Orm\Stamps;

#[Kind('id', 'int'), Kind('customer_id', 'int'), Kind('state', 'enum', State::class), Kind('placed_at', 'moment'), Kind('changed_at', 'moment')]
final class Order extends Record
{
    use Stamps;

    protected array $extra = ['total'];

    public function customer(): Relation
    {
        return $this->one(Customer::class);
    }

    public function lines(): Relation
    {
        return $this->many(Line::class);
    }

    public static function filterIn(Select $select, State ...$states): void
    {
        $select->where('state', 'in', array_column($states, 'value'));
    }

    public static function filterPlacedBetween(Select $select, DateTimeInterface $from, DateTimeInterface $to): void
    {
        $select->where('placed_at', '>=', $from)->where('placed_at', '<', $to);
    }

    protected function showTotal(): float
    {
        return round($this->lines->total(static fn(Line $line): float => $line->amount()), 2);
    }

    public function move(State $to): static
    {
        if (!in_array($to, $this->state->next(), true)) {
            throw new \DomainException("An order that is {$this->state->value} cannot become {$to->value}");
        }
        $this->state = $to;
        return $this;
    }
}
