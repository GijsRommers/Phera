--TEST--
Complete calendar fields, DST gaps and folds, fractional suffixes and extended years
--FILE--
<?php
date_default_timezone_set('UTC');
foreach (['DateTime', 'DateTimeImmutable'] as $class) {
    $ny = new DateTimeZone('America/New_York');
    foreach (['2024-03-10 02:30:00', '2024-11-03 01:15:00', '2024-02-29 12:34:56'] as $in) {
        $date = $class::createFromFormat('Y-m-d H:i:s', $in, $ny);
        echo $date->format('Y-m-d H:i:s P T I U'), "\n";
    }
    $class::createFromFormat('Y-m-d H:i:s', '2023-02-29 01:02:03');
    echo $class::getLastErrors()['warning_count'], "\n";
    $date = $class::createFromFormat('Y-m-d H:i:s.u', '2000-02-29 04:05:06.078901', new DateTimeZone('+05:45'));
    var_dump($class::getLastErrors());
    echo $date->format('Y-m-d\TH:i:s.u\Z e'), "\n", $date->format('c Y-m-d\TH:i:sP'), "\n";
    echo (new $class('-0001-01-02 03:04:05'))->format('Y-m-d H:i:s c'), "\n";
    echo (new $class('+10000-01-02 03:04:05'))->format('Y-m-d\TH:i:sP c'), "\n";
}
?>
--EXPECT--
2024-03-10 03:30:00 -04:00 EDT 1 1710055800
2024-11-03 01:15:00 -04:00 EDT 1 1730610900
2024-02-29 12:34:56 -05:00 EST 0 1709228096
1
bool(false)
2000-02-29T04:05:06.078901Z +05:45
2000-02-29T04:05:06+05:45 2000-02-29T04:05:06+05:45
-0001-01-02 03:04:05 -001-01-02T03:04:05+00:00
10000-01-02T03:04:05+00:00 10000-01-02T03:04:05+00:00
2024-03-10 03:30:00 -04:00 EDT 1 1710055800
2024-11-03 01:15:00 -04:00 EDT 1 1730610900
2024-02-29 12:34:56 -05:00 EST 0 1709228096
1
bool(false)
2000-02-29T04:05:06.078901Z +05:45
2000-02-29T04:05:06+05:45 2000-02-29T04:05:06+05:45
-0001-01-02 03:04:05 -001-01-02T03:04:05+00:00
10000-01-02T03:04:05+00:00 10000-01-02T03:04:05+00:00
