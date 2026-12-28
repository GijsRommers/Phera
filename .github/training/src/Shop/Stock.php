<?php
declare(strict_types=1);

namespace Training\Shop;

/** Counts what is left. */
class Stock
{
    /** @var array<int, int> */
    protected array $reserved = [];

    public function reserve(string $event, Order $order): bool
    {
        foreach ($order->lines as $line) {
            $this->reserved[$line->product_id] = ($this->reserved[$line->product_id] ?? 0) + $line->quantity;
        }
        return array_sum($this->reserved) < 1000;
    }

    public function left(Product $product): int
    {
        return max(0, $product->stock - ($this->reserved[$product->id] ?? 0));
    }
}
