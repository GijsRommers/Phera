<?php
// Ordinary functions and methods with a loop in them, called many times with
// short, middling and long inputs. The caller's loop is in a function too.
final class Random
{
    public function __construct(private int $state) {}
    public function next(int $below): int
    {
        $this->state = ($this->state * 1103515245 + 12345) & 0x7fffffff;
        return ($this->state >> 8) % $below;
    }
}

final class Account
{
    private int $balance = 0;
    private int $entries = 0;
    public function __construct(private int $limit) {}
    public function fits(int $amount): bool { return $this->balance + $amount <= $this->limit; }
    public function add(int $amount): void { $this->balance += $amount; $this->entries++; }
    public function balance(): int { return $this->balance; }
    public function entries(): int { return $this->entries; }
    public function reset(): void { $this->balance = 0; }
}

final class Curve
{
    public function __construct(private float $a, private float $b, private float $c) {}
    public function at(float $x): float { return ($this->a * $x + $this->b) * $x + $this->c; }

    public function area(float $from, float $to, int $steps): float
    {
        $width = ($to - $from) / $steps;
        $sum = 0.0;
        for ($i = 0; $i < $steps; $i++) {
            $sum += $this->at($from + ($i + 0.5) * $width);
        }
        return $sum * $width;
    }
}

function is_prime(int $n): bool
{
    if ($n < 2) return false;
    for ($d = 2; $d * $d <= $n; $d++) {
        if ($n % $d === 0) return false;
    }
    return true;
}

function common_divisor(int $a, int $b): int
{
    while ($b !== 0) {
        $rest = $a % $b;
        $a = $b;
        $b = $rest;
    }
    return $a;
}

function step(int $n): int { return $n % 2 === 0 ? $n >> 1 : 3 * $n + 1; }

function steps_to_one(int $n): int
{
    $steps = 0;
    while ($n !== 1) {
        $n = step($n);
        $steps++;
    }
    return $steps;
}

function book(Account $account, Random $random, int $count): int
{
    $refused = 0;
    for ($i = 0; $i < $count; $i++) {
        $amount = $random->next(500);
        if ($account->fits($amount)) {
            $account->add($amount);
        } else {
            $account->reset();
            $refused++;
        }
    }
    return $refused;
}

function run(int $rounds): string
{
    $random = new Random(42);
    $account = new Account(100000);
    $curve = new Curve(0.5, -1.25, 3.0);
    $primes = $divisors = $steps = $refused = 0;
    $area = 0.0;
    for ($i = 1; $i <= $rounds; $i++) {
        $primes += is_prime($i * 7 + 1) ? 1 : 0;
        $divisors += common_divisor($i, $rounds - $i);
        $steps += steps_to_one($i);
        $refused += book($account, $random, $i % 10 === 0 ? 400 : $i % 7);
        $area += $curve->area(0.0, $i % 5, $i % 3 === 0 ? 150 : 12);
    }
    return "$primes $divisors $steps $refused {$account->entries()} {$account->balance()} " . round($area, 4);
}

echo run(6000), "\n";
