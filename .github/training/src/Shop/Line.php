<?php
declare(strict_types=1);

namespace Training\Shop;

use Training\Orm\Kind;
use Training\Orm\Record;
use Training\Orm\Relation;

#[Kind('id', 'int'), Kind('order_id', 'int'), Kind('product_id', 'int'), Kind('quantity', 'int'), Kind('price', 'money')]
final class Line extends Record
{
    protected array $private = ['order_id'];

    public function product(): Relation
    {
        return $this->one(Product::class);
    }

    public function amount(): float
    {
        return $this->quantity * $this->price;
    }
}
