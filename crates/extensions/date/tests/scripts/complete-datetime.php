<?php
foreach (['UTC', 'Europe/Brussels', 'America/New_York', '+05:30'] as $name) {
    $zone = new DateTimeZone($name);
    foreach ([
        '2023-02-29 12:00:00', '2024-02-29 12:00:00',
        '1900-02-29 12:00:00', '2000-02-29 12:00:00',
        '0000-01-01 00:00:00', '9999-12-31 23:59:59',
        '2024-03-10 02:30:00', '2024-11-03 01:30:00',
        '2024-03-31 02:30:00.123456', '2024-10-27 02:30:00.000013',
        '2024-01-01 24:00:00', '2024-01-01 23:59:60',
        '2024-01-01 00:00:0x', '2024-01-01 00:00:00.000000',
    ] as $input) {
        $format = strlen($input) === 19 ? 'Y-m-d H:i:s' : 'Y-m-d H:i:s.u';
        $date = DateTimeImmutable::createFromFormat($format, $input, $zone);
        var_dump($date && $date->format($format) === $input, DateTimeImmutable::getLastErrors());
        if ($date) {
            echo $date->format('U.u e T P'), "\n";
            $copy = new DateTime($date->format($format), $zone);
            $copy->setTimezone(new DateTimeZone('UTC'));
            echo $copy->format('U.u e T P'), "\n";
        }
    }
}
// A half-hour gap, a skipped day, and an overlap whose later offset is zero.
foreach ([
    'Australia/Lord_Howe' => '2024-10-06 02:15:00.000007',
    'Pacific/Apia' => '2011-12-30 12:34:56.789123',
    'Europe/London' => '2024-10-27 01:30:00.123456',
] as $name => $input) {
    $date = DateTime::createFromFormat('Y-m-d H:i:s.u', $input, new DateTimeZone($name));
    echo $date->format('Y-m-d H:i:s.u P T U'), "\n";
}
DateTime::createFromFormat('Y-m-d H:i:s', 'bad');
new DateTime('now');
var_dump(DateTime::getLastErrors());
