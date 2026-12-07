<?php
$date = new DateTimeImmutable('2024-03-31 12:34:56.123456', new DateTimeZone('Europe/Brussels'));
foreach ([59, 60, 61] as $padding) {
    // The four-digit year ends just before, at, and just beyond the scratch boundary.
    echo $date->format(str_repeat('-', $padding) . 'Y'), "\n";
}
foreach ([str_repeat('c', 3) . '\\Y', str_repeat('-', 63) . 'e', str_repeat('r', 65), "D W o N z\0\\"] as $format) {
    echo bin2hex($date->format($format)), "\n";
}
