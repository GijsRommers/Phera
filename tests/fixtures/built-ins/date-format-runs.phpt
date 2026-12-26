--TEST--
Date fields and consecutive directives preserve escapes, expanded years and local time
--FILE--
<?php
$dates = [
    new DateTimeImmutable('0000-02-29 01:02:03.000009', new DateTimeZone('UTC')),
    new DateTime('-0001-12-31 23:59:58.999999', new DateTimeZone('-03:30')),
    new DateTimeImmutable('+10000-01-01 00:00:00', new DateTimeZone('+05:45')),
    new DateTime('2024-03-31 02:15:00.010203', new DateTimeZone('Europe/Brussels')),
    new DateTimeImmutable('2024-11-03 01:30:00.300400', new DateTimeZone('America/New_York')),
];
foreach ($dates as $date) {
    foreach (['Y', 'm', 'd', 'H', 'i', 's', 'u', 'c', 'Y-m-d H:i:s', 'x-m-d\TH:i:s.uP', 'X-m-d H:i:s.v'] as $format) {
        echo $date->format($format), '|';
    }
    echo "\n";
}
$date = $dates[3];
foreach (['\\Y-m-d \\H:i:s', 'Y-\\m-d H:\\i:s', 'Y-m-dH:i:sY-m-d', "Y-m-d\0H:i:s\xff\\", str_repeat('Y-m-d H:i:s.u|', 3)] as $format) {
    $text = date_format($date, $format);
    echo str_contains($format, "\0") ? bin2hex($text) : $text, "\n";
}
?>
--EXPECT--
0000|02|29|01|02|03|000009|0000-02-29T01:02:03+00:00|0000-02-29 01:02:03|0000-02-29T01:02:03.000009+00:00|+0000-02-29 01:02:03.000|
-0001|12|31|23|59|58|999999|-001-12-31T23:59:58-03:30|-0001-12-31 23:59:58|-0001-12-31T23:59:58.999999-03:30|-0001-12-31 23:59:58.999|
10000|01|01|00|00|00|000000|10000-01-01T00:00:00+05:45|10000-01-01 00:00:00|+10000-01-01T00:00:00.000000+05:45|+10000-01-01 00:00:00.000|
2024|03|31|03|15|00|010203|2024-03-31T03:15:00+02:00|2024-03-31 03:15:00|2024-03-31T03:15:00.010203+02:00|+2024-03-31 03:15:00.010|
2024|11|03|01|30|00|300400|2024-11-03T01:30:00-04:00|2024-11-03 01:30:00|2024-11-03T01:30:00.300400-04:00|+2024-11-03 01:30:00.300|
Y-03-31 H:15:00
2024-m-31 03:i:00
2024-03-3103:15:002024-03-31
323032342d30332d33310030333a31353a3030ff00
2024-03-31 03:15:00.010203|2024-03-31 03:15:00.010203|2024-03-31 03:15:00.010203|
