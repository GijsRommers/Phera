--TEST--
Time zones, differences and intervals made at method sites, with every shape that needs the ordinary call
--FILE--
<?php
// Method sites run these without a frame. Every shape below must behave as
// the ordinary call: the same values, classes, errors and object numbers.
class Zone extends DateTimeZone {
    public $label = 'zone';
    public function getName(): string { return 'Zone:' . parent::getName(); }
}
class Bare extends DateTimeZone { public function __construct() {} }
class BareDate extends DateTimeImmutable { public function __construct() {} }
class BareInterval extends DateInterval { public function __construct() {} }
class Day extends DateTimeImmutable { public $note = 'kept'; }
class Span extends DateInterval {
    public $extra = 1;
    public function __construct(string $text) { parent::__construct($text); }
}
class Loud { public function __toString(): string { echo "[converted]"; return 'P3D'; } }

// Paths differ between checkouts.
set_error_handler(function ($level, $message) { echo "[$level] $message\n"; return true; });

function show(callable $call): void {
    try {
        $value = $call();
        echo is_object($value) ? get_class($value) . ' ' . json_encode($value) : var_export($value, true), "\n";
    } catch (Throwable $e) {
        echo get_class($e), ': ', str_replace(__FILE__, 'FILE', $e->getMessage()), ' @', $e->getLine(), ' #', count($e->getTrace()), "\n";
    }
}

$names = ['UTC', 'utc', 'Europe/Brussels', 'europe/BRUSSELS', 'America/Argentina/ComodRivadavia', 'EST', 'est5edt',
    'GMT+0', 'Etc/GMT+12', '+02:00', '-0330', 'CEST', 'Nope/Zone', 'Europe/', '', 'Europe/Brussels ', "UTC\0x", str_repeat('A/b', 90)];
for ($round = 0; $round < 3; $round++) {
    foreach ($names as $name) {
        show(fn() => (new DateTimeZone($name))->getName());
        show(fn() => (new DateTimeImmutable('2025-03-30 01:30:00', new DateTimeZone($name)))->getTimezone());
    }
}
echo "-- zones\n";
$date = new DateTimeImmutable('2025-01-31 10:20:30.5', new DateTimeZone('Europe/Brussels'));
$mutable = new DateTime('2025-01-31 10:20:30.5', new DateTimeZone('-05:00'));
$day = new Day('2025-06-01 12:00:00 CEST');
$day->note = 'changed';
for ($round = 0; $round < 3; $round++) {
    foreach ([$date, $mutable, $day] as $object) {
        show(fn() => $object->getTimezone());
        show(fn() => $object->getTimezone() === $object->getTimezone());
        show(fn() => $object->setTimezone(new DateTimeZone('Asia/Kolkata')));
        show(fn() => $object->setTimezone(new Zone('Asia/Tokyo'))->getTimezone());
        show(fn() => $object->setTimezone('UTC'));
        show(fn() => $object->setTimezone(new Bare));
        show(fn() => $object->getTimezone(1));
    }
    show(fn() => (new Zone('Asia/Tokyo'))->getName());
    show(fn() => (new Bare)->getName());
    show(fn() => (new BareDate)->getTimezone());
    show(fn() => (new BareDate)->setTimezone(new DateTimeZone('UTC')));
}
var_dump($day->setTimezone(new DateTimeZone('UTC'))->note, $date->format('c e'), $mutable->format('c e'));
var_dump(spl_object_id($date->getTimezone()) === spl_object_id($date->getTimezone()));

echo "-- diff\n";
$others = [new DateTimeImmutable('2024-02-29 23:59:59.75', new DateTimeZone('Europe/Brussels')), new DateTime('2025-07-01', new DateTimeZone('America/New_York')),
    new Day('2025-03-31 10:20:30', new DateTimeZone('Europe/Brussels')), $date, $mutable];
for ($round = 0; $round < 3; $round++) {
    foreach ($others as $other) {
        show(fn() => $date->diff($other));
        show(fn() => $date->diff($other, true));
        show(fn() => $date->diff($other, 1));
        show(fn() => $date->diff(absolute: true, targetObject: $other)->format('%R%a %y-%m-%d %h:%i:%s.%F %%'));
    }
    show(fn() => $date->diff(new BareDate));
    show(fn() => (new BareDate)->diff($date));
    show(fn() => $date->diff(null));
    show(fn() => $date->diff('2025-01-01'));
    show(fn() => $date->diff());
}

echo "-- intervals\n";
$specs = ['P1Y2M3DT4H5M6S', 'P2W', 'PT36H', 'P0001-02-03T04:05:06', 'P1DT', 'P', '', 'xx', "P1D\0", '2025-01-01T00:00:00Z/2025-02-03T00:00:00Z',
    '2025-01-01T00:00:00Z', 'R3/P1D', 5, 1.5, null, true, [], new Loud];
for ($round = 0; $round < 3; $round++) {
    foreach ($specs as $spec) {
        show(fn() => new DateInterval($spec));
        show(fn() => new Span($spec));
    }
    show(fn() => (new BareInterval)->format('%d'));
    show(fn() => (new DateInterval('P40DT3H'))->format('%d %D %a %H%%%x%'));
    show(fn() => (new DateInterval('P1D'))->format(12));
    show(fn() => (new DateInterval('P1D'))->format([]));
}
$interval = new DateInterval('P1D');
show(fn() => $interval->__construct('P2M'));
show(fn() => $interval->__construct('bad'));
$interval->d = 4;
$interval->f = 0.25;
$copy = clone $interval;
$copy->invert = 1;
var_dump($interval->format('%m %d %F %R'), $copy->format('%m %d %F %R'), $date->add($copy)->format('c u'), $date->sub($interval)->format('c u'));
$weekday = DateInterval::createFromDateString('next weekday');
print_r($weekday);
var_dump($date->add($weekday)->format('c'));
show(fn() => $date->sub($weekday));
foreach (new DatePeriod($date, DateInterval::createFromDateString('last thursday of next month'), 3) as $next) echo $next->format('c'), "\n";
--EXPECT--
'UTC'
DateTimeZone {"timezone_type":3,"timezone":"UTC"}
'UTC'
DateTimeZone {"timezone_type":2,"timezone":"UTC"}
'Europe/Brussels'
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
'europe/BRUSSELS'
DateTimeZone {"timezone_type":3,"timezone":"europe\/BRUSSELS"}
'America/Argentina/ComodRivadavia'
DateTimeZone {"timezone_type":3,"timezone":"America\/Argentina\/ComodRivadavia"}
'EST'
DateTimeZone {"timezone_type":2,"timezone":"EST"}
'est5edt'
DateTimeZone {"timezone_type":3,"timezone":"est5edt"}
'+00:00'
DateTimeZone {"timezone_type":1,"timezone":"+00:00"}
'Etc/GMT+12'
DateTimeZone {"timezone_type":3,"timezone":"Etc\/GMT+12"}
'+02:00'
DateTimeZone {"timezone_type":1,"timezone":"+02:00"}
'-03:30'
DateTimeZone {"timezone_type":1,"timezone":"-03:30"}
'CEST'
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @35 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @34 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @35 #3
'UTC'
DateTimeZone {"timezone_type":3,"timezone":"UTC"}
'UTC'
DateTimeZone {"timezone_type":2,"timezone":"UTC"}
'Europe/Brussels'
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
'europe/BRUSSELS'
DateTimeZone {"timezone_type":3,"timezone":"europe\/BRUSSELS"}
'America/Argentina/ComodRivadavia'
DateTimeZone {"timezone_type":3,"timezone":"America\/Argentina\/ComodRivadavia"}
'EST'
DateTimeZone {"timezone_type":2,"timezone":"EST"}
'est5edt'
DateTimeZone {"timezone_type":3,"timezone":"est5edt"}
'+00:00'
DateTimeZone {"timezone_type":1,"timezone":"+00:00"}
'Etc/GMT+12'
DateTimeZone {"timezone_type":3,"timezone":"Etc\/GMT+12"}
'+02:00'
DateTimeZone {"timezone_type":1,"timezone":"+02:00"}
'-03:30'
DateTimeZone {"timezone_type":1,"timezone":"-03:30"}
'CEST'
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @35 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @34 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @35 #3
'UTC'
DateTimeZone {"timezone_type":3,"timezone":"UTC"}
'UTC'
DateTimeZone {"timezone_type":2,"timezone":"UTC"}
'Europe/Brussels'
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
'europe/BRUSSELS'
DateTimeZone {"timezone_type":3,"timezone":"europe\/BRUSSELS"}
'America/Argentina/ComodRivadavia'
DateTimeZone {"timezone_type":3,"timezone":"America\/Argentina\/ComodRivadavia"}
'EST'
DateTimeZone {"timezone_type":2,"timezone":"EST"}
'est5edt'
DateTimeZone {"timezone_type":3,"timezone":"est5edt"}
'+00:00'
DateTimeZone {"timezone_type":1,"timezone":"+00:00"}
'Etc/GMT+12'
DateTimeZone {"timezone_type":3,"timezone":"Etc\/GMT+12"}
'+02:00'
DateTimeZone {"timezone_type":1,"timezone":"+02:00"}
'-03:30'
DateTimeZone {"timezone_type":1,"timezone":"-03:30"}
'CEST'
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Nope/Zone) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/) @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone () @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (Europe/Brussels ) @35 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @34 #3
ValueError: DateTimeZone::__construct(): Argument #1 ($timezone) must not contain any null bytes @35 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @34 #3
DateInvalidTimeZoneException: DateTimeZone::__construct(): Unknown or bad timezone (A/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/bA/b) @35 #3
-- zones
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
false
DateTimeImmutable {"date":"2025-01-31 14:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTimeImmutable {"date":"2025-01-31 10:20:30.500000","timezone_type":3,"timezone":"Europe\/Brussels"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":1,"timezone":"-05:00"}
false
DateTime {"date":"2025-01-31 20:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTime {"date":"2025-02-01 00:20:30.500000","timezone_type":3,"timezone":"Asia\/Tokyo"}
ArgumentCountError: DateTime::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
false
Day {"note":"changed","date":"2025-06-01 15:30:00.000000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
Day {"note":"changed","date":"2025-06-01 12:00:00.000000","timezone_type":2,"timezone":"CEST"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
'Zone:Asia/Tokyo'
DateObjectError: Object of type Bare (inheriting DateTimeZone) has not been correctly initialized by calling parent::__construct() in its constructor @54 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @55 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @56 #3
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
false
DateTimeImmutable {"date":"2025-01-31 14:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTimeImmutable {"date":"2025-01-31 10:20:30.500000","timezone_type":3,"timezone":"Europe\/Brussels"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
false
DateTime {"date":"2025-01-31 20:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTime {"date":"2025-02-01 00:20:30.500000","timezone_type":3,"timezone":"Asia\/Tokyo"}
ArgumentCountError: DateTime::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
false
Day {"note":"changed","date":"2025-06-01 15:30:00.000000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
Day {"note":"changed","date":"2025-06-01 12:00:00.000000","timezone_type":2,"timezone":"CEST"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
'Zone:Asia/Tokyo'
DateObjectError: Object of type Bare (inheriting DateTimeZone) has not been correctly initialized by calling parent::__construct() in its constructor @54 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @55 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @56 #3
DateTimeZone {"timezone_type":3,"timezone":"Europe\/Brussels"}
false
DateTimeImmutable {"date":"2025-01-31 14:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTimeImmutable {"date":"2025-01-31 10:20:30.500000","timezone_type":3,"timezone":"Europe\/Brussels"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
false
DateTime {"date":"2025-01-31 20:50:30.500000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
DateTime {"date":"2025-02-01 00:20:30.500000","timezone_type":3,"timezone":"Asia\/Tokyo"}
ArgumentCountError: DateTime::getTimezone() expects exactly 0 arguments, 1 given @51 #3
DateTimeZone {"timezone_type":2,"timezone":"CEST"}
false
Day {"note":"changed","date":"2025-06-01 15:30:00.000000","timezone_type":3,"timezone":"Asia\/Kolkata"}
DateTimeZone {"timezone_type":3,"timezone":"Asia\/Tokyo"}
TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given @49 #3
Day {"note":"changed","date":"2025-06-01 12:00:00.000000","timezone_type":2,"timezone":"CEST"}
ArgumentCountError: DateTimeImmutable::getTimezone() expects exactly 0 arguments, 1 given @51 #3
'Zone:Asia/Tokyo'
DateObjectError: Object of type Bare (inheriting DateTimeZone) has not been correctly initialized by calling parent::__construct() in its constructor @54 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @55 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @56 #3
string(7) "changed"
string(41) "2025-01-31T10:20:30+01:00 Europe/Brussels"
string(36) "2025-02-01T00:20:30+09:00 Asia/Tokyo"
bool(true)
-- diff
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":1,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
'+336 0-11-1 10:20:30.750000 %'
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
'+150 0-4-30 18:39:29.500000 %'
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
'+58 0-1-27 23:59:59.500000 %'
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 0:0:0.000000 %'
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 6:0:0.000000 %'
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @71 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @72 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, null given @73 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, string given @74 #3
ArgumentCountError: DateTimeImmutable::diff() expects at least 1 argument, 0 given @75 #3
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":1,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
'+336 0-11-1 10:20:30.750000 %'
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
'+150 0-4-30 18:39:29.500000 %'
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
'+58 0-1-27 23:59:59.500000 %'
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 0:0:0.000000 %'
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 6:0:0.000000 %'
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @71 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @72 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, null given @73 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, string given @74 #3
ArgumentCountError: DateTimeImmutable::diff() expects at least 1 argument, 0 given @75 #3
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":1,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
DateInterval {"y":0,"m":11,"d":1,"h":10,"i":20,"s":30,"f":0.75,"invert":0,"days":336,"from_string":false}
'+336 0-11-1 10:20:30.750000 %'
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
DateInterval {"y":0,"m":4,"d":30,"h":18,"i":39,"s":29,"f":0.5,"invert":0,"days":150,"from_string":false}
'+150 0-4-30 18:39:29.500000 %'
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
DateInterval {"y":0,"m":1,"d":27,"h":23,"i":59,"s":59,"f":0.5,"invert":0,"days":58,"from_string":false}
'+58 0-1-27 23:59:59.500000 %'
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 0:0:0.000000 %'
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":6,"i":0,"s":0,"f":0,"invert":0,"days":0,"from_string":false}
'+0 0-0-0 6:0:0.000000 %'
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @71 #3
DateObjectError: Object of type BareDate (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor @72 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, null given @73 #3
TypeError: DateTimeImmutable::diff(): Argument #1 ($targetObject) must be of type DateTimeInterface, string given @74 #3
ArgumentCountError: DateTimeImmutable::diff() expects at least 1 argument, 0 given @75 #3
-- intervals
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (P) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P) @14 #4
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
DateMalformedIntervalStringException: Unknown or bad format () @14 #4
DateMalformedIntervalStringException: Unknown or bad format (xx) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (xx) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
Span {"extra":1,"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @83 #3
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (5) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (1.5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1.5) @14 #4
[8192] DateInterval::__construct(): Passing null to parameter #1 ($duration) of type string is deprecated
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, null given, called in FILE on line 84 @14 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @14 #4
TypeError: DateInterval::__construct(): Argument #1 ($duration) must be of type string, array given @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, array given, called in FILE on line 84 @14 #3
[converted]DateInterval {"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
[converted]Span {"extra":1,"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateObjectError: Object of type BareInterval (inheriting DateInterval) has not been correctly initialized by calling parent::__construct() in its constructor @86 #3
'40 40 (unknown) 03%%x'
'12'
TypeError: DateInterval::format(): Argument #1 ($format) must be of type string, array given @89 #3
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (P) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P) @14 #4
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
DateMalformedIntervalStringException: Unknown or bad format () @14 #4
DateMalformedIntervalStringException: Unknown or bad format (xx) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (xx) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
Span {"extra":1,"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @83 #3
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (5) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (1.5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1.5) @14 #4
[8192] DateInterval::__construct(): Passing null to parameter #1 ($duration) of type string is deprecated
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, null given, called in FILE on line 84 @14 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @14 #4
TypeError: DateInterval::__construct(): Argument #1 ($duration) must be of type string, array given @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, array given, called in FILE on line 84 @14 #3
[converted]DateInterval {"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
[converted]Span {"extra":1,"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateObjectError: Object of type BareInterval (inheriting DateInterval) has not been correctly initialized by calling parent::__construct() in its constructor @86 #3
'40 40 (unknown) 03%%x'
'12'
TypeError: DateInterval::format(): Argument #1 ($format) must be of type string, array given @89 #3
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":14,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":0,"h":36,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P1DT) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (P) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (P) @14 #4
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
DateMalformedIntervalStringException: Unknown or bad format () @14 #4
DateMalformedIntervalStringException: Unknown or bad format (xx) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (xx) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateInterval {"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
Span {"extra":1,"y":0,"m":1,"d":2,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":33,"from_string":false}
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @83 #3
DateMalformedIntervalStringException: Failed to parse interval (2025-01-01T00:00:00Z) @14 #4
DateInterval {"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
Span {"extra":1,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateMalformedIntervalStringException: Unknown or bad format (5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (5) @14 #4
DateMalformedIntervalStringException: Unknown or bad format (1.5) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1.5) @14 #4
[8192] DateInterval::__construct(): Passing null to parameter #1 ($duration) of type string is deprecated
DateMalformedIntervalStringException: Unknown or bad format () @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, null given, called in FILE on line 84 @14 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @83 #3
DateMalformedIntervalStringException: Unknown or bad format (1) @14 #4
TypeError: DateInterval::__construct(): Argument #1 ($duration) must be of type string, array given @83 #3
TypeError: Span::__construct(): Argument #1 ($text) must be of type string, array given, called in FILE on line 84 @14 #3
[converted]DateInterval {"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
[converted]Span {"extra":1,"y":0,"m":0,"d":3,"h":0,"i":0,"s":0,"f":0,"invert":0,"days":false,"from_string":false}
DateObjectError: Object of type BareInterval (inheriting DateInterval) has not been correctly initialized by calling parent::__construct() in its constructor @86 #3
'40 40 (unknown) 03%%x'
'12'
TypeError: DateInterval::format(): Argument #1 ($format) must be of type string, array given @89 #3
NULL
DateMalformedIntervalStringException: Unknown or bad format (bad) @93 #3
string(12) "2 4 250000 +"
string(12) "2 4 250000 -"
string(32) "2024-11-27T10:20:30+01:00 250000"
string(32) "2024-11-27T10:20:30+01:00 250000"
DateInterval Object
(
    [from_string] => 1
    [date_string] => next weekday
)
string(25) "2025-02-03T10:20:30+01:00"
DateInvalidOperationException: DateTimeImmutable::sub(): Only non-special relative time specifications are supported for subtraction @102 #3
2025-01-31T10:20:30+01:00
2025-02-27T10:20:30+01:00
2025-03-27T10:20:30+01:00
2025-04-24T10:20:30+02:00
