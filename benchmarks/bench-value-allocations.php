<?php

// Select a case to measure it independently. Each case prints a checksum.
function empty_result(): array {
    return [];
}

function default_array(array $items = []): array {
    return $items;
}

function read_empty_arrays(int $iterations): int {
    $sum = 0;
    for ($i = 0; $i < $iterations; $i++) {
        $sum += count(array_keys(empty_result()))
            + count(array_values(default_array()))
            + count(array_filter([])) + 1;
    }
    return $sum;
}

function keyed_literals(int $iterations): int {
    $sum = 0;
    for ($i = 0; $i < $iterations; $i++) {
        $row = ['a' => $i, 'b' => 2];
        $sum += $row['a'] + $row['b'];
    }
    return $sum;
}

function array_unions(int $iterations): int {
    $empty = [];
    $left = [10, 20, 30];
    $right = [1 => 99, 'new' => 40];
    $sum = 0;
    for ($i = 0; $i < $iterations; $i++) {
        $fromRight = $empty + $left;
        $fromLeft = $left + $empty;
        $combined = $left + $right;
        $writable = ['a' => $i];
        $writable += $right;
        $sum += $fromRight[0] + $fromLeft[1] + $combined['new'] + $writable['a'];
    }
    return $sum;
}

function empty_concats(int $iterations): int {
    $empty = '';
    $text = str_repeat('abc', 10);
    $sum = 0;
    for ($i = 0; $i < $iterations; $i++) {
        $assigned = $empty;
        $assigned .= $text;
        $assigned .= $empty;
        $interpolated = "{$empty}{$text}{$empty}";
        $sum += strlen($assigned) + strlen($interpolated)
            + strlen($text . $empty) + strlen((string) ($i % 10));
    }
    return $sum;
}

$iterations = 500_000;
$case = $argv[1] ?? 'all';
if ($case === 'empty' || $case === 'all') {
    echo 'empty ', read_empty_arrays($iterations), "\n";
}
if ($case === 'keyed' || $case === 'all') {
    echo 'keyed ', keyed_literals($iterations), "\n";
}
if ($case === 'union' || $case === 'all') {
    echo 'union ', array_unions($iterations), "\n";
}
if ($case === 'concat' || $case === 'all') {
    echo 'concat ', empty_concats($iterations), "\n";
}
