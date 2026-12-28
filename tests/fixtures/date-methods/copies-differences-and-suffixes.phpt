--TEST--
Dates copy, compare and differ around transitions, and canonical timestamps keep their zone
--FILE--
<?php
date_default_timezone_set('America/New_York');

class Stamp extends DateTimeImmutable
{
    public string $label = 'default';
}

function show(DateTimeInterface $date): string
{
    $zone = $date->getTimezone();
    return get_class($date) . ' ' . $date->format('Y-m-d H:i:s.u e T P U') . ' ' . $zone->getName();
}

echo "-- suffixes\n";
$inputs = [
    '2026-01-15', '2026-07-15T10:20:30', '2026-01-15 10:20:30Z', '2026-01-15T10:20:30.123Z',
    '2026-01-15 10:20:30 UTC', '2026-01-15 10:20:30 GMT', '2026-01-15 10:20:30 +0000',
    '2026-01-15T10:20:30.5-05:30', '2026-01-15T10:20:30.123456+02:00', '2026-01-15 24:00:00 UTC',
    '2026-02-30 10:20:30 GMT', '2026-01-15 10:20:30 CEST', '2026-01-15 10:20:30.1234567Z',
    '2026-03-08 02:30:00', '2026-11-01 01:30:00',
];
foreach ($inputs as $input) {
    echo $input, ' => ', strtotime($input), ' | ', show(new DateTime($input)), ' | ';
    echo show(new DateTimeImmutable($input, new DateTimeZone('Europe/Brussels'))), ' ';
    echo json_encode(DateTime::getLastErrors()), "\n";
}
var_dump(strtotime('2026-01-15 10:20:30 +2500'), strtotime('2026-13-15 10:20:30 GMT'));
var_dump(DateTime::createFromFormat('Y-m-d H:i:s.u', '2026-01-15 10:20:30.12GMT'));
var_dump(DateTime::createFromFormat('Y-m-d H:i:s', '2026-01-15T10:20:30'));
echo show(DateTime::createFromFormat('Y-m-d H:i:s.u', '2026-01-15 10:20:30.123456')), "\n";

echo "-- copies\n";
$source = new DateTime('2026-03-08 03:30:00.25');
$copy = Stamp::createFromInterface($source);
$copy2 = Stamp::createFromMutable($source);
$source->modify('+1 year');
echo show($copy), ' ', $copy->label, "\n", show($copy2), "\n", show($source), "\n";
echo show(DateTime::createFromInterface($copy)), "\n", show(DateTime::createFromImmutable($copy)), "\n";
echo show(DateTimeImmutable::createFromInterface($copy)), "\n";
$blank = (new ReflectionClass('DateTime'))->newInstanceWithoutConstructor();
foreach ([
    fn() => DateTimeImmutable::createFromInterface($blank),
    fn() => DateTimeImmutable::createFromMutable($copy),
    fn() => DateTime::createFromImmutable($source),
    fn() => DateTime::createFromInterface('now'),
    fn() => $blank < $source,
    fn() => $source < $blank,
] as $call) {
    try {
        var_dump($call());
    } catch (Throwable $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}
var_dump($copy == $copy2, $copy < $source, $copy <=> $source, $source > $copy, $copy == new stdClass);

echo "-- differences\n";
foreach (['America/New_York', 'Europe/Brussels', 'Australia/Lord_Howe', 'America/Sao_Paulo', 'UTC', 'Asia/Kolkata'] as $name) {
    $zone = new DateTimeZone($name);
    foreach ([
        ['2026-03-07 12:00', '2026-03-08 12:00'], ['2026-03-08 01:30', '2026-03-08 03:30'],
        ['2026-10-31 12:00', '2026-11-01 12:00'], ['2026-11-01 00:30', '2026-11-01 05:30'],
        ['2026-03-28 02:30', '2026-03-29 03:30'], ['2026-10-24 02:30', '2026-10-25 02:30'],
        ['2026-04-04 02:00', '2026-04-05 01:45'], ['2026-10-03 02:10', '2026-10-04 02:40'],
        ['2010-02-20 23:30', '2010-02-21 23:30'], ['2050-07-01 00:00', '2049-01-31 13:00'],
        ['1960-01-01 00:00', '2026-12-28 11:59'],
    ] as [$from, $to]) {
        $a = new DateTimeImmutable($from, $zone);
        $b = new DateTimeImmutable($to, $zone);
        echo $name, ' ', $from, ' ', $to, ' ', $a->diff($b)->format('%R%y-%m-%d %h:%i:%s %a');
        echo ' ', $b->diff($a)->format('%R%y-%m-%d %h:%i:%s %a'), "\n";
    }
}
--EXPECT--
-- suffixes
2026-01-15 => 1768453200 | DateTime 2026-01-15 00:00:00.000000 America/New_York EST -05:00 1768453200 America/New_York | DateTimeImmutable 2026-01-15 00:00:00.000000 Europe/Brussels CET +01:00 1768431600 Europe/Brussels false
2026-07-15T10:20:30 => 1784125230 | DateTime 2026-07-15 10:20:30.000000 America/New_York EDT -04:00 1784125230 America/New_York | DateTimeImmutable 2026-07-15 10:20:30.000000 Europe/Brussels CEST +02:00 1784103630 Europe/Brussels false
2026-01-15 10:20:30Z => 1768472430 | DateTime 2026-01-15 10:20:30.000000 Z Z +00:00 1768472430 Z | DateTimeImmutable 2026-01-15 10:20:30.000000 Z Z +00:00 1768472430 Z false
2026-01-15T10:20:30.123Z => 1768472430 | DateTime 2026-01-15 10:20:30.123000 Z Z +00:00 1768472430 Z | DateTimeImmutable 2026-01-15 10:20:30.123000 Z Z +00:00 1768472430 Z false
2026-01-15 10:20:30 UTC => 1768472430 | DateTime 2026-01-15 10:20:30.000000 UTC UTC +00:00 1768472430 UTC | DateTimeImmutable 2026-01-15 10:20:30.000000 UTC UTC +00:00 1768472430 UTC false
2026-01-15 10:20:30 GMT => 1768472430 | DateTime 2026-01-15 10:20:30.000000 GMT GMT +00:00 1768472430 GMT | DateTimeImmutable 2026-01-15 10:20:30.000000 GMT GMT +00:00 1768472430 GMT false
2026-01-15 10:20:30 +0000 => 1768472430 | DateTime 2026-01-15 10:20:30.000000 +00:00 GMT+0000 +00:00 1768472430 +00:00 | DateTimeImmutable 2026-01-15 10:20:30.000000 +00:00 GMT+0000 +00:00 1768472430 +00:00 false
2026-01-15T10:20:30.5-05:30 => 1768492230 | DateTime 2026-01-15 10:20:30.500000 -05:30 GMT-0530 -05:30 1768492230 -05:30 | DateTimeImmutable 2026-01-15 10:20:30.500000 -05:30 GMT-0530 -05:30 1768492230 -05:30 false
2026-01-15T10:20:30.123456+02:00 => 1768465230 | DateTime 2026-01-15 10:20:30.123456 +02:00 GMT+0200 +02:00 1768465230 +02:00 | DateTimeImmutable 2026-01-15 10:20:30.123456 +02:00 GMT+0200 +02:00 1768465230 +02:00 false
2026-01-15 24:00:00 UTC => 1768521600 | DateTime 2026-01-16 00:00:00.000000 UTC UTC +00:00 1768521600 UTC | DateTimeImmutable 2026-01-16 00:00:00.000000 UTC UTC +00:00 1768521600 UTC {"warning_count":1,"warnings":{"24":"The parsed time was invalid"},"error_count":0,"errors":[]}
2026-02-30 10:20:30 GMT => 1772446830 | DateTime 2026-03-02 10:20:30.000000 GMT GMT +00:00 1772446830 GMT | DateTimeImmutable 2026-03-02 10:20:30.000000 GMT GMT +00:00 1772446830 GMT {"warning_count":1,"warnings":{"24":"The parsed date was invalid"},"error_count":0,"errors":[]}
2026-01-15 10:20:30 CEST => 1768465230 | DateTime 2026-01-15 10:20:30.000000 CEST CEST +02:00 1768465230 CEST | DateTimeImmutable 2026-01-15 10:20:30.000000 CEST CEST +02:00 1768465230 CEST false
2026-01-15 10:20:30.1234567Z => 1768472430 | DateTime 2026-01-15 10:20:30.123456 Z Z +00:00 1768472430 Z | DateTimeImmutable 2026-01-15 10:20:30.123456 Z Z +00:00 1768472430 Z false
2026-03-08 02:30:00 => 1772955000 | DateTime 2026-03-08 03:30:00.000000 America/New_York EDT -04:00 1772955000 America/New_York | DateTimeImmutable 2026-03-08 02:30:00.000000 Europe/Brussels CET +01:00 1772933400 Europe/Brussels false
2026-11-01 01:30:00 => 1793511000 | DateTime 2026-11-01 01:30:00.000000 America/New_York EDT -04:00 1793511000 America/New_York | DateTimeImmutable 2026-11-01 01:30:00.000000 Europe/Brussels CET +01:00 1793493000 Europe/Brussels false
bool(false)
bool(false)
bool(false)
bool(false)
DateTime 2026-01-15 10:20:30.123456 America/New_York EST -05:00 1768490430 America/New_York
-- copies
Stamp 2026-03-08 03:30:00.250000 America/New_York EDT -04:00 1772955000 America/New_York default
Stamp 2026-03-08 03:30:00.250000 America/New_York EDT -04:00 1772955000 America/New_York
DateTime 2027-03-08 03:30:00.250000 America/New_York EST -05:00 1804494600 America/New_York
DateTime 2026-03-08 03:30:00.250000 America/New_York EDT -04:00 1772955000 America/New_York
DateTime 2026-03-08 03:30:00.250000 America/New_York EDT -04:00 1772955000 America/New_York
DateTimeImmutable 2026-03-08 03:30:00.250000 America/New_York EDT -04:00 1772955000 America/New_York
DateObjectError: Object of type DateTime has not been correctly initialized by calling parent::__construct() in its constructor
TypeError: DateTimeImmutable::createFromMutable(): Argument #1 ($object) must be of type DateTime, Stamp given
TypeError: DateTime::createFromImmutable(): Argument #1 ($object) must be of type DateTimeImmutable, DateTime given
TypeError: DateTime::createFromInterface(): Argument #1 ($object) must be of type DateTimeInterface, string given
DateObjectError: Trying to compare an incomplete DateTime or DateTimeImmutable object
DateObjectError: Trying to compare an incomplete DateTime or DateTimeImmutable object
bool(true)
bool(true)
int(-1)
bool(true)
bool(false)
-- differences
America/New_York 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/New_York 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 1:0:0 0 -0-0-0 1:0:0 0
America/New_York 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/New_York 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 6:0:0 0 -0-0-0 6:0:0 0
America/New_York 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
America/New_York 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/New_York 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:45:0 0 -0-0-0 23:45:0 0
America/New_York 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
America/New_York 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/New_York 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
America/New_York 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
Europe/Brussels 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Europe/Brussels 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 2:0:0 0 -0-0-0 2:0:0 0
Europe/Brussels 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Europe/Brussels 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 5:0:0 0 -0-0-0 5:0:0 0
Europe/Brussels 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
Europe/Brussels 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Europe/Brussels 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:45:0 0 -0-0-0 23:45:0 0
Europe/Brussels 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
Europe/Brussels 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Europe/Brussels 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
Europe/Brussels 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
Australia/Lord_Howe 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Australia/Lord_Howe 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 2:0:0 0 -0-0-0 2:0:0 0
Australia/Lord_Howe 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Australia/Lord_Howe 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 5:0:0 0 -0-0-0 5:0:0 0
Australia/Lord_Howe 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
Australia/Lord_Howe 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Australia/Lord_Howe 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:75:0 0 -0-0-0 23:75:0 0
Australia/Lord_Howe 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
Australia/Lord_Howe 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Australia/Lord_Howe 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
Australia/Lord_Howe 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
America/Sao_Paulo 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/Sao_Paulo 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 2:0:0 0 -0-0-0 2:0:0 0
America/Sao_Paulo 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/Sao_Paulo 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 5:0:0 0 -0-0-0 5:0:0 0
America/Sao_Paulo 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
America/Sao_Paulo 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/Sao_Paulo 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:45:0 0 -0-0-0 23:45:0 0
America/Sao_Paulo 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
America/Sao_Paulo 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
America/Sao_Paulo 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
America/Sao_Paulo 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
UTC 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
UTC 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 2:0:0 0 -0-0-0 2:0:0 0
UTC 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
UTC 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 5:0:0 0 -0-0-0 5:0:0 0
UTC 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
UTC 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
UTC 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:45:0 0 -0-0-0 23:45:0 0
UTC 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
UTC 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
UTC 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
UTC 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
Asia/Kolkata 2026-03-07 12:00 2026-03-08 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Asia/Kolkata 2026-03-08 01:30 2026-03-08 03:30 +0-0-0 2:0:0 0 -0-0-0 2:0:0 0
Asia/Kolkata 2026-10-31 12:00 2026-11-01 12:00 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Asia/Kolkata 2026-11-01 00:30 2026-11-01 05:30 +0-0-0 5:0:0 0 -0-0-0 5:0:0 0
Asia/Kolkata 2026-03-28 02:30 2026-03-29 03:30 +0-0-1 1:0:0 1 -0-0-1 1:0:0 1
Asia/Kolkata 2026-10-24 02:30 2026-10-25 02:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Asia/Kolkata 2026-04-04 02:00 2026-04-05 01:45 +0-0-0 23:45:0 0 -0-0-0 23:45:0 0
Asia/Kolkata 2026-10-03 02:10 2026-10-04 02:40 +0-0-1 0:30:0 1 -0-0-1 0:30:0 1
Asia/Kolkata 2010-02-20 23:30 2010-02-21 23:30 +0-0-1 0:0:0 1 -0-0-1 0:0:0 1
Asia/Kolkata 2050-07-01 00:00 2049-01-31 13:00 -1-5-0 11:0:0 515 +1-4-30 11:0:0 515
Asia/Kolkata 1960-01-01 00:00 2026-12-28 11:59 +66-11-27 11:59:0 24468 -66-11-27 11:59:0 24468
