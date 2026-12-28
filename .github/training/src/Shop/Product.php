<?php
declare(strict_types=1);

namespace Training\Shop;

use Training\Orm\Kind;
use Training\Orm\Record;
use Training\Support\Words;

#[Kind('id', 'int'), Kind('price', 'money'), Kind('stock', 'int'), Kind('labels', 'list'), Kind('added_at', 'moment')]
final class Product extends Record
{
    protected array $extra = ['address', 'available'];

    protected function showAddress(): string
    {
        return Words::address($this->name) . '-' . $this->id;
    }

    protected function showAvailable(): bool
    {
        return $this->stock > 0;
    }

    public function isLabelled(string $label): bool
    {
        return in_array($label, $this->labels, true);
    }
}
