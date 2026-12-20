<?php
declare(strict_types=1);

namespace NativeString;

final class Vocabulary
{
    public const RULE = '(dog|cat|mouse|sparrow|giraffe|koala|dolphin|lizard|elk|crow|rabbit|duck|eagle|bird|puppy|kitten)';
}

function scan(array $subjects, int $rounds): int
{
    $sum = 0;
    $matches = [];
    for ($i = 0; $i < $rounds; ++$i) {
        $text = $subjects[$i & 3];
        if (preg_match('/^' . Vocabulary::RULE . '$/', $text, $matches)) {
            $sum += strlen($matches[1]);
        }
    }
    return $sum;
}

function scanWithHandler(array $subjects, int $rounds): int
{
    $sum = 0;
    $matches = [];
    try {
        for ($i = 0; $i < $rounds; ++$i) {
            $text = $subjects[$i & 3];
            if (preg_match('/^' . Vocabulary::RULE . '$/', $text, $matches)) {
                $sum += strlen($matches[1]);
            }
        }
    } finally {
        ++$sum;
    }
    return $sum;
}

$subjects = ['dog', 'rabbit', 'none', 'eagle'];
$mode = $argv[1] ?? 'both';
$rounds = (int) ($argv[2] ?? 400000);
if ($mode === 'plain' || $mode === 'both') {
    echo scan($subjects, $rounds), "\n";
}
if ($mode === 'handler' || $mode === 'both') {
    echo scanWithHandler($subjects, $rounds), "\n";
}
