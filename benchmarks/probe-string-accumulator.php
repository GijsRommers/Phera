<?php
declare(strict_types=1);

namespace StringAccumulator;

// Each record starts with a shared prefix. Append a sequence number directly
// and build a second field from short strings and an interpolated integer.
function records(string $prefix, string $kind, int $count): int
{
    $bytes = 0;
    for ($i = 0; $i < $count; ++$i) {
        $row = $prefix;
        $row .= $i;
        $row .= "\0";
        $row .= $kind . '/' . $i . "/end";
        $bytes += strlen($row);
    }
    return $bytes;
}

$count = (int) ($argv[1] ?? 150000);
foreach (['id:', str_repeat('shared-', 8)] as $prefix) {
    echo records($prefix, 'item', $count), ' ', $prefix, "\n";
}
