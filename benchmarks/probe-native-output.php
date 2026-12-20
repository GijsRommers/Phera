<?php
declare(strict_types=1);

namespace NativeOutput;

// Each invocation starts with an undefined output local. A loop inside
// capture() would measure reuse of a reference after the first iteration.
function capture(string $subject): int
{
    if (preg_match('/^([a-z]+)-([0-9]+)$/', $subject, $matches)) {
        return strlen($matches[1]) + (int) $matches[2];
    }
    return count($matches);
}

function scan(array $subjects, int $rounds): int
{
    $sum = 0;
    for ($i = 0; $i < $rounds; ++$i) {
        $sum += capture($subjects[$i & 3]);
    }
    return $sum;
}

echo scan(['cat-1', 'dog-3', 'invalid', 'mouse-5'], (int) ($argv[1] ?? 400000)), "\n";
