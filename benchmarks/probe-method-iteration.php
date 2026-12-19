<?php
declare(strict_types=1);

class Reading
{
    public const WEIGHT = 3;
    public int $sum = 0;
    public array $values = [];

    public function weight(): int
    {
        return static::WEIGHT;
    }

    public function accumulate(): void
    {
        foreach ($this->values as $value) {
            $this->sum += $value;
        }
    }
}

function measure(Reading $reading, int $rounds, int $fillAt): int
{
    $weight = 0;
    try {
        for ($i = 0; $i < $rounds; ++$i) {
            if ($i === $fillAt) {
                $reading->values = [1];
            }
            $weight += $reading->weight();
            $reading->accumulate();
        }
    } finally {
        $weight += $reading->sum;
    }
    return $weight;
}

$rounds = (int)($argv[2] ?? 100000);
foreach (['empty' => $rounds, 'full' => 0, 'change' => intdiv($rounds, 2)] as $case => $fillAt) {
    if (!isset($argv[1]) || $case === $argv[1]) {
        echo measure(new Reading(), $rounds, $fillAt), "\n";
    }
}
