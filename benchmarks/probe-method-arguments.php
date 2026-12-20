<?php
declare(strict_types=1);

class Meter
{
    public function delta(int $from, int $to, int $weight, int $extra = 1): int
    {
        return ($to - $from) * $weight + $extra;
    }
}

function sample(Meter $meter, int $rounds, bool $inline): int
{
    $sum = 0;
    $lo = 12;
    $weight = 7;
    if ($inline) {
        for ($i = 0; $i < $rounds; ++$i) {
            $sum += ($i - $lo) * $weight + 1;
            $sum += ($lo - $i) * $weight + $lo;
        }
    } else {
        for ($i = 0; $i < $rounds; ++$i) {
            $sum += $meter->delta($lo, $i, $weight);
            $sum += $meter->delta($i, $lo, $weight, $lo);
        }
    }
    return $sum;
}

echo sample(new Meter(), (int)($argv[2] ?? 600000), ($argv[1] ?? '') === 'inline'), "\n";
