--TEST--
Date constructors reject uninitialized zones and clear state on failed reinitialization
--FILE--
<?php
class BadZone extends DateTimeZone { function __construct() {} }
class Sub extends DateTimeImmutable {}
foreach ([new BadZone, new DateTimeZone('Asia/Tokyo')] as $z) {
    foreach (['@123', 'now', '2025-11-29 12:34:56.1234'] as $time) {
        try {
            $d = new Sub($time, $z);
            echo $d->getTimezone()->getName(), "\n";
        } catch (Throwable $e) { echo get_class($e), "\n"; }
    }
}
foreach (['DateTime', 'DateTimeImmutable'] as $class) {
    $dt = new $class('@120');
    $dt->__construct('@456');
    echo $dt->format('U'), "\n";
    try { $dt->__construct('!!'); }
    catch (Throwable $e) { echo get_class($e), "\n"; }
    try { echo $dt->format('U'), "\n"; }
    catch (Throwable $e) { echo get_class($e), "\n"; }
}
?>
--EXPECT--
Error
Error
Error
+00:00
Asia/Tokyo
Asia/Tokyo
456
DateMalformedStringException
DateObjectError
456
DateMalformedStringException
DateObjectError
