<?php
declare(strict_types=1);
namespace Predicate;

function classify(array $items, int $count): int
{
    $score = 0;
    for ($i = 0; $i < $count; ++$i) {
        $s = $items[$i & 7];
        if (is_numeric($s)) {
            ++$score;
        }
        if (is_numeric($s) || is_numeric($items[1])) {
            $score += 2;
        }
        $first = mb_substr($s, 0, 1);
        if ($first === 'x') {
            $score += 4;
        } elseif ($first === 'y') {
            $score += 8;
        } elseif ($first === 'z') {
            $score += 16;
        }
        if (preg_match('/^([a-z])/', $s, $match)) {
            $score += strlen($match[1]);
        }
    }
    return $score;
}

echo classify(['x', '10', 'y', 'xx', '00', '', ' 2.4', 'z9'], (int)($argv[1] ?? 100000)), "\n";
