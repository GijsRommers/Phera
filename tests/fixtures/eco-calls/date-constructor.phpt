--TEST--
Complete dates respect timezones, subclass construction, and shared parser diagnostics
--FILE--
<?php
date_default_timezone_set('UTC');
class Stamp extends DateTimeImmutable {}
class CustomStamp extends DateTime {
    public function __construct($time) {
        echo "custom\n";
        parent::__construct($time);
    }
}
$tz = new DateTimeZone('Asia/Kolkata');
new DateTime('2024-02-31 16:00:00');
echo DateTimeImmutable::getLastErrors()['warning_count'], "\n";
$date = new Stamp('2024-02-29 12:34:56.123456', $tz);
echo get_class($date), ' ', $date->format('Y-m-d H:i:s.u P'), "\n";
var_dump(DateTime::getLastErrors());
echo (new DateTimeImmutable('@-1', $tz))->format('U P'), "\n";
echo (new DateTime('@12.125', null))->format('U.u P'), "\n";
echo (new CustomStamp('@23'))->format('U'), "\n";
foreach (['', 'now'] as $now) {
    echo (new DateTimeImmutable($now, $tz))->getTimezone()->getName(), "\n";
}
echo (new DateTime())->getTimezone()->getName(), "\n";
try { new DateTimeImmutable('!invalid'); }
catch (DateMalformedStringException $e) { echo "invalid\n"; }
var_dump(DateTime::getLastErrors() !== false);
new DateTime('@0');
var_dump(DateTime::getLastErrors());
?>
--EXPECT--
1
Stamp 2024-02-29 12:34:56.123456 +05:30
bool(false)
-1 +00:00
12.125000 +00:00
custom
23
Asia/Kolkata
Asia/Kolkata
UTC
invalid
bool(true)
bool(false)
