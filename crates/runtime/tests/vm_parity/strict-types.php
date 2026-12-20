<?php
// Nothing is converted in a file with strict types, except int to float.
declare(strict_types=1);

final class Money
{
    public function __construct(private float $amount) {}

    public function with(float $amount): static
    {
        return new static($amount);
    }

    public function amount(): float
    {
        return $this->amount;
    }
}

function total(int $times): float
{
    $money = new Money(2);
    $sum = 0.0;
    for ($i = 0; $i < $times; $i++) {
        $sum += $money->with(4)->amount();
    }
    return $sum;
}

function text(string $text): string
{
    return $text;
}

var_dump(total(5));
foreach ([fn() => text(5), fn() => strlen(5), fn() => new Money('1.5'), fn() => str_repeat('a', '3')] as $call) {
    try {
        var_dump($call());
    } catch (TypeError $error) {
        echo preg_replace('~/\S+/~', '', $error->getMessage()), "\n";
    }
}
