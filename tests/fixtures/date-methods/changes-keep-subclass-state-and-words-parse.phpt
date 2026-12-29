--TEST--
Changed dates keep their class and properties, and relative words parse as in PHP
--FILE--
<?php
date_default_timezone_set('Europe/Amsterdam');
class Moment extends DateTimeImmutable {
    public int $calls = 0;
    public ?string $note = null;
    public array $list = [1];
    protected $locale = 'en';
    public function __construct($time = 'now', $zone = null) { $this->calls++; parent::__construct($time, $zone); }

    public function shift(string $by): static { return parent::modify($by); }
}
#[AllowDynamicProperties] class Mutable extends DateTime { public $note = 'default'; }
class Ending extends DateTimeImmutable { public function __destruct() { echo "ended ", $this->format('H:i'), "\n"; } }
class Unready extends DateTimeImmutable { public function __construct() {} }
class Zone extends DateTimeZone {}

function dump(object $value): void { ob_start(); var_dump($value); echo preg_replace('/#\d+/', '', ob_get_clean()); }
function show(string $label, callable $f): void {
    try { $value = $f(); } catch (Throwable $e) { $value = get_class($e) . ': ' . $e->getMessage(); }
    if ($value instanceof DateTimeInterface) $value = get_class($value) . ' ' . $value->format('Y-m-d H:i:s.u e P');
    echo $label, ': ', json_encode($value), "\n";
}
$changes = [
    'modify' => fn($d) => $d->modify('+1 month'),
    'modify month edge' => fn($d) => $d->modify('first day of next month midnight'),
    'modify weekday' => fn($d) => $d->modify('last friday of january 2025 noon'),
    'modify time' => fn($d) => $d->modify('T10:20:30.5'),
    'modify epoch' => fn($d) => $d->modify('@86400'),
    'modify usec' => fn($d) => $d->modify('-1 usec'),
    'modify empty' => fn($d) => $d->modify(''),
    'modify wrong' => fn($d) => $d->modify('nonsense'),
    'modify warning' => fn($d) => $d->modify('2024-02-31'),
    'modify int' => fn($d) => $d->modify(5),
    'setTime' => fn($d) => $d->setTime(25, -1, 61, 1500000),
    'setTime two' => fn($d) => $d->setTime(2, 30),
    'setTime string' => fn($d) => $d->setTime('4', 5),
    'setTime one' => fn($d) => $d->setTime(4),
    'setDate' => fn($d) => $d->setDate(2024, 14, -3),
    'setISODate' => fn($d) => $d->setISODate(2024, 1),
    'setTimestamp' => fn($d) => $d->setTimestamp(1711846800),
    'setTimestamp float' => fn($d) => $d->setTimestamp(1.0),
    'setMicrosecond' => fn($d) => $d->setMicrosecond(42),
    'setMicrosecond range' => fn($d) => $d->setMicrosecond(1000000),
    'setTimezone' => fn($d) => $d->setTimezone(new DateTimeZone('America/New_York')),
    'setTimezone fixed' => fn($d) => $d->setTimezone(new Zone('+05:30')),
    'setTimezone abbreviation' => fn($d) => $d->setTimezone(new DateTimeZone('EDT')),
    'setTimezone wrong' => fn($d) => $d->setTimezone('UTC'),
    'add' => fn($d) => $d->add(new DateInterval('P1M2DT3H')),
    'sub' => fn($d) => $d->sub(new DateInterval('PT36H')),
    'add special' => fn($d) => $d->add(DateInterval::createFromDateString('next weekday')),
    'sub special' => fn($d) => $d->sub(DateInterval::createFromDateString('next weekday')),
    'add wrong' => fn($d) => $d->add(new stdClass),
];
foreach ([DateTimeImmutable::class, DateTime::class, Moment::class, Mutable::class] as $class) {
    foreach ($changes as $name => $change) {
        // In the spring gap's night, with a fraction.
        for ($i = 0; $i < 2; $i++) {
            $date = new $class('2024-03-30 02:30:00.250000');
            show("$class $name", fn() => $change($date));
        }
        show('  original', fn() => $date);
        show('  errors', fn() => DateTime::getLastErrors());
    }
    $date = new $class('2024-01-31');
    show('same object', fn() => $date->modify('+1 day') === $date);
    show('same object', fn() => $date->setTime(1, 1) === $date);
}

// The copy takes over the properties, without a constructor.
$moment = new Moment('2024-05-17 13:45:09');
$moment->note = 'kept';
$later = $moment->modify('+1 day')->setTime(9, 0)->add(new DateInterval('P1D'))->setTimezone(new DateTimeZone('UTC'));
$later->list[] = 2;
dump($later);
echo json_encode([$moment->list, $moment->calls, $later->calls, $moment->shift('+1 week')->note]), "\n";
unset($moment->note);
$bare = $moment->modify('+1 day');
var_dump((new ReflectionProperty(Moment::class, 'note'))->isInitialized($bare));
$plain = new Mutable('2024-01-01'); $plain->extra = [1]; $plain->modify('+1 day'); dump($plain);

$ending = new Ending('2024-01-01 10:00'); $next = $ending->modify('+1 hour'); unset($ending); echo "between\n"; unset($next);
foreach ($changes as $name => $change) show("unready $name", fn() => $change(new Unready));

foreach (['Moment', 'Mutable', 'DateTime', 'DateTimeImmutable', 'Ending'] as $class) {
    show('timestamp', fn() => $class::createFromTimestamp(1700000000));
    show('timestamp float', fn() => $class::createFromTimestamp(1700000000.25));
    show('timestamp string', fn() => $class::createFromTimestamp('1700000000'));
}
$summer = new DateTimeImmutable('2024-07-01'); $winter = new DateTime('2024-01-01');
foreach (['UTC', 'Europe/Amsterdam', '+02:00', '-03:30', 'EST', 'EDT'] as $name) {
    $zone = new Zone($name);
    show("offset $name", fn() => [$zone->getOffset($summer), $zone->getOffset($winter)]);
}
show('offset unready', fn() => $zone->getOffset(new Unready));
show('offset wrong', fn() => $zone->getOffset(new stdClass));

foreach (['SEPT 5', 'Sept. 5', 'september 5', 'sep 5', '5 IX 2024', '5 viii 2024', 'XII 2024', 'mon', 'Mondays', 'months', '+2 mons', '+1 month', '+3 secs', '-2 weekdays', 'tHird tuesday of may 2024', 'eighth day', 'eight day', 'this week', 'fifth week', '-0044-03-15', '+12024-01-01', 't1530', 'T15:30', 'thu 10am', 'back of 7pm', 'front of 5', '4 µs ago', '2 forthnights', 'wed', 'weds', 'may', 'mayor', 'marching', 'second', 'sat sun'] as $text) {
    show($text, function () use ($text) { $p = date_parse($text); unset($p['warning_count'], $p['error_count']); return $p; });
}

--EXPECT--
DateTimeImmutable modify: "DateTimeImmutable 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
DateTimeImmutable modify: "DateTimeImmutable 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify month edge: "DateTimeImmutable 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
DateTimeImmutable modify month edge: "DateTimeImmutable 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify weekday: "DateTimeImmutable 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
DateTimeImmutable modify weekday: "DateTimeImmutable 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify time: "DateTimeImmutable 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
DateTimeImmutable modify time: "DateTimeImmutable 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify epoch: "DateTimeImmutable 1970-01-02 00:00:00.000000 +00:00 +00:00"
DateTimeImmutable modify epoch: "DateTimeImmutable 1970-01-02 00:00:00.000000 +00:00 +00:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify usec: "DateTimeImmutable 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
DateTimeImmutable modify usec: "DateTimeImmutable 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable modify empty: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string () at position 0 ( ): Empty string"
DateTimeImmutable modify empty: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string () at position 0 ( ): Empty string"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Empty string"]}
DateTimeImmutable modify wrong: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
DateTimeImmutable modify wrong: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"6":"Double timezone specification"},"error_count":1,"errors":["The timezone could not be found in the database"]}
DateTimeImmutable modify warning: "DateTimeImmutable 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTimeImmutable modify warning: "DateTimeImmutable 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"11":"The parsed date was invalid"},"error_count":0,"errors":[]}
DateTimeImmutable modify int: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
DateTimeImmutable modify int: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Unexpected character"]}
DateTimeImmutable setTime: "DateTimeImmutable 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
DateTimeImmutable setTime: "DateTimeImmutable 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTime two: "DateTimeImmutable 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
DateTimeImmutable setTime two: "DateTimeImmutable 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTime string: "DateTimeImmutable 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
DateTimeImmutable setTime string: "DateTimeImmutable 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTime one: "ArgumentCountError: DateTimeImmutable::setTime() expects at least 2 arguments, 1 given"
DateTimeImmutable setTime one: "ArgumentCountError: DateTimeImmutable::setTime() expects at least 2 arguments, 1 given"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setDate: "DateTimeImmutable 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTimeImmutable setDate: "DateTimeImmutable 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setISODate: "DateTimeImmutable 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTimeImmutable setISODate: "DateTimeImmutable 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimestamp: "DateTimeImmutable 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
DateTimeImmutable setTimestamp: "DateTimeImmutable 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimestamp float: "DateTimeImmutable 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
DateTimeImmutable setTimestamp float: "DateTimeImmutable 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setMicrosecond: "DateTimeImmutable 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
DateTimeImmutable setMicrosecond: "DateTimeImmutable 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setMicrosecond range: "DateRangeError: DateTimeImmutable::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
DateTimeImmutable setMicrosecond range: "DateRangeError: DateTimeImmutable::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimezone: "DateTimeImmutable 2024-03-29 21:30:00.250000 America\/New_York -04:00"
DateTimeImmutable setTimezone: "DateTimeImmutable 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimezone fixed: "DateTimeImmutable 2024-03-30 07:00:00.250000 +05:30 +05:30"
DateTimeImmutable setTimezone fixed: "DateTimeImmutable 2024-03-30 07:00:00.250000 +05:30 +05:30"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimezone abbreviation: "DateTimeImmutable 2024-03-29 21:30:00.250000 EDT -04:00"
DateTimeImmutable setTimezone abbreviation: "DateTimeImmutable 2024-03-29 21:30:00.250000 EDT -04:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable setTimezone wrong: "TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
DateTimeImmutable setTimezone wrong: "TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable add: "DateTimeImmutable 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
DateTimeImmutable add: "DateTimeImmutable 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable sub: "DateTimeImmutable 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
DateTimeImmutable sub: "DateTimeImmutable 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable add special: "DateTimeImmutable 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
DateTimeImmutable add special: "DateTimeImmutable 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable sub special: "DateInvalidOperationException: DateTimeImmutable::sub(): Only non-special relative time specifications are supported for subtraction"
DateTimeImmutable sub special: "DateInvalidOperationException: DateTimeImmutable::sub(): Only non-special relative time specifications are supported for subtraction"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTimeImmutable add wrong: "TypeError: DateTimeImmutable::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
DateTimeImmutable add wrong: "TypeError: DateTimeImmutable::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
  original: "DateTimeImmutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
same object: false
same object: false
DateTime modify: "DateTime 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
DateTime modify: "DateTime 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTime 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
DateTime modify month edge: "DateTime 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
DateTime modify month edge: "DateTime 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  original: "DateTime 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  errors: false
DateTime modify weekday: "DateTime 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
DateTime modify weekday: "DateTime 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTime 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  errors: false
DateTime modify time: "DateTime 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
DateTime modify time: "DateTime 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  errors: false
DateTime modify epoch: "DateTime 1970-01-02 00:00:00.000000 +00:00 +00:00"
DateTime modify epoch: "DateTime 1970-01-02 00:00:00.000000 +00:00 +00:00"
  original: "DateTime 1970-01-02 00:00:00.000000 +00:00 +00:00"
  errors: false
DateTime modify usec: "DateTime 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
DateTime modify usec: "DateTime 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  errors: false
DateTime modify empty: "DateMalformedStringException: DateTime::modify(): Failed to parse time string () at position 0 ( ): Empty string"
DateTime modify empty: "DateMalformedStringException: DateTime::modify(): Failed to parse time string () at position 0 ( ): Empty string"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Empty string"]}
DateTime modify wrong: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
DateTime modify wrong: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"6":"Double timezone specification"},"error_count":1,"errors":["The timezone could not be found in the database"]}
DateTime modify warning: "DateTime 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTime modify warning: "DateTime 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"11":"The parsed date was invalid"},"error_count":0,"errors":[]}
DateTime modify int: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
DateTime modify int: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Unexpected character"]}
DateTime setTime: "DateTime 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
DateTime setTime: "DateTime 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setTime two: "DateTime 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
DateTime setTime two: "DateTime 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setTime string: "DateTime 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
DateTime setTime string: "DateTime 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setTime one: "ArgumentCountError: DateTime::setTime() expects at least 2 arguments, 1 given"
DateTime setTime one: "ArgumentCountError: DateTime::setTime() expects at least 2 arguments, 1 given"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setDate: "DateTime 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTime setDate: "DateTime 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTime 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setISODate: "DateTime 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
DateTime setISODate: "DateTime 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setTimestamp: "DateTime 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
DateTime setTimestamp: "DateTime 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  original: "DateTime 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  errors: false
DateTime setTimestamp float: "DateTime 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
DateTime setTimestamp float: "DateTime 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  original: "DateTime 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setMicrosecond: "DateTime 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
DateTime setMicrosecond: "DateTime 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  errors: false
DateTime setMicrosecond range: "DateRangeError: DateTime::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
DateTime setMicrosecond range: "DateRangeError: DateTime::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime setTimezone: "DateTime 2024-03-29 21:30:00.250000 America\/New_York -04:00"
DateTime setTimezone: "DateTime 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  original: "DateTime 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  errors: false
DateTime setTimezone fixed: "DateTime 2024-03-30 07:00:00.250000 +05:30 +05:30"
DateTime setTimezone fixed: "DateTime 2024-03-30 07:00:00.250000 +05:30 +05:30"
  original: "DateTime 2024-03-30 07:00:00.250000 +05:30 +05:30"
  errors: false
DateTime setTimezone abbreviation: "DateTime 2024-03-29 21:30:00.250000 EDT -04:00"
DateTime setTimezone abbreviation: "DateTime 2024-03-29 21:30:00.250000 EDT -04:00"
  original: "DateTime 2024-03-29 21:30:00.250000 EDT -04:00"
  errors: false
DateTime setTimezone wrong: "TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
DateTime setTimezone wrong: "TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime add: "DateTime 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
DateTime add: "DateTime 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTime 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
DateTime sub: "DateTime 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
DateTime sub: "DateTime 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  original: "DateTime 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime add special: "DateTime 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
DateTime add special: "DateTime 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "DateTime 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
DateTime sub special: "DateInvalidOperationException: DateTime::sub(): Only non-special relative time specifications are supported for subtraction"
DateTime sub special: "DateInvalidOperationException: DateTime::sub(): Only non-special relative time specifications are supported for subtraction"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
DateTime add wrong: "TypeError: DateTime::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
DateTime add wrong: "TypeError: DateTime::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
  original: "DateTime 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
same object: true
same object: true
Moment modify: "Moment 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
Moment modify: "Moment 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify month edge: "Moment 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
Moment modify month edge: "Moment 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify weekday: "Moment 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
Moment modify weekday: "Moment 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify time: "Moment 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
Moment modify time: "Moment 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify epoch: "Moment 1970-01-02 00:00:00.000000 +00:00 +00:00"
Moment modify epoch: "Moment 1970-01-02 00:00:00.000000 +00:00 +00:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify usec: "Moment 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
Moment modify usec: "Moment 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment modify empty: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string () at position 0 ( ): Empty string"
Moment modify empty: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string () at position 0 ( ): Empty string"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Empty string"]}
Moment modify wrong: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
Moment modify wrong: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"6":"Double timezone specification"},"error_count":1,"errors":["The timezone could not be found in the database"]}
Moment modify warning: "Moment 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
Moment modify warning: "Moment 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"11":"The parsed date was invalid"},"error_count":0,"errors":[]}
Moment modify int: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
Moment modify int: "DateMalformedStringException: DateTimeImmutable::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Unexpected character"]}
Moment setTime: "Moment 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
Moment setTime: "Moment 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTime two: "Moment 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
Moment setTime two: "Moment 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTime string: "Moment 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
Moment setTime string: "Moment 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTime one: "ArgumentCountError: DateTimeImmutable::setTime() expects at least 2 arguments, 1 given"
Moment setTime one: "ArgumentCountError: DateTimeImmutable::setTime() expects at least 2 arguments, 1 given"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setDate: "Moment 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
Moment setDate: "Moment 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setISODate: "Moment 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
Moment setISODate: "Moment 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimestamp: "Moment 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
Moment setTimestamp: "Moment 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimestamp float: "Moment 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
Moment setTimestamp float: "Moment 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setMicrosecond: "Moment 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
Moment setMicrosecond: "Moment 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setMicrosecond range: "DateRangeError: DateTimeImmutable::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
Moment setMicrosecond range: "DateRangeError: DateTimeImmutable::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimezone: "Moment 2024-03-29 21:30:00.250000 America\/New_York -04:00"
Moment setTimezone: "Moment 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimezone fixed: "Moment 2024-03-30 07:00:00.250000 +05:30 +05:30"
Moment setTimezone fixed: "Moment 2024-03-30 07:00:00.250000 +05:30 +05:30"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimezone abbreviation: "Moment 2024-03-29 21:30:00.250000 EDT -04:00"
Moment setTimezone abbreviation: "Moment 2024-03-29 21:30:00.250000 EDT -04:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment setTimezone wrong: "TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
Moment setTimezone wrong: "TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment add: "Moment 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
Moment add: "Moment 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment sub: "Moment 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
Moment sub: "Moment 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment add special: "Moment 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
Moment add special: "Moment 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment sub special: "DateInvalidOperationException: DateTimeImmutable::sub(): Only non-special relative time specifications are supported for subtraction"
Moment sub special: "DateInvalidOperationException: DateTimeImmutable::sub(): Only non-special relative time specifications are supported for subtraction"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Moment add wrong: "TypeError: DateTimeImmutable::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
Moment add wrong: "TypeError: DateTimeImmutable::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
  original: "Moment 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
same object: false
same object: false
Mutable modify: "Mutable 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
Mutable modify: "Mutable 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Mutable 2024-04-30 02:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
Mutable modify month edge: "Mutable 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
Mutable modify month edge: "Mutable 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  original: "Mutable 2024-04-01 00:00:00.000000 Europe\/Amsterdam +02:00"
  errors: false
Mutable modify weekday: "Mutable 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
Mutable modify weekday: "Mutable 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  original: "Mutable 2025-01-31 12:00:00.000000 Europe\/Amsterdam +01:00"
  errors: false
Mutable modify time: "Mutable 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
Mutable modify time: "Mutable 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-30 10:20:30.500000 Europe\/Amsterdam +01:00"
  errors: false
Mutable modify epoch: "Mutable 1970-01-02 00:00:00.000000 +00:00 +00:00"
Mutable modify epoch: "Mutable 1970-01-02 00:00:00.000000 +00:00 +00:00"
  original: "Mutable 1970-01-02 00:00:00.000000 +00:00 +00:00"
  errors: false
Mutable modify usec: "Mutable 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
Mutable modify usec: "Mutable 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-30 02:30:00.249999 Europe\/Amsterdam +01:00"
  errors: false
Mutable modify empty: "DateMalformedStringException: DateTime::modify(): Failed to parse time string () at position 0 ( ): Empty string"
Mutable modify empty: "DateMalformedStringException: DateTime::modify(): Failed to parse time string () at position 0 ( ): Empty string"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Empty string"]}
Mutable modify wrong: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
Mutable modify wrong: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (nonsense) at position 0 (n): The timezone could not be found in the database"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"6":"Double timezone specification"},"error_count":1,"errors":["The timezone could not be found in the database"]}
Mutable modify warning: "Mutable 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
Mutable modify warning: "Mutable 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-02 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":1,"warnings":{"11":"The parsed date was invalid"},"error_count":0,"errors":[]}
Mutable modify int: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
Mutable modify int: "DateMalformedStringException: DateTime::modify(): Failed to parse time string (5) at position 0 (5): Unexpected character"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: {"warning_count":0,"warnings":[],"error_count":1,"errors":["Unexpected character"]}
Mutable setTime: "Mutable 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
Mutable setTime: "Mutable 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-31 01:00:02.500000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setTime two: "Mutable 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
Mutable setTime two: "Mutable 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-30 02:30:00.000000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setTime string: "Mutable 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
Mutable setTime string: "Mutable 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-30 04:05:00.000000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setTime one: "ArgumentCountError: DateTime::setTime() expects at least 2 arguments, 1 given"
Mutable setTime one: "ArgumentCountError: DateTime::setTime() expects at least 2 arguments, 1 given"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setDate: "Mutable 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
Mutable setDate: "Mutable 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Mutable 2025-01-28 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setISODate: "Mutable 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
Mutable setISODate: "Mutable 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-01-01 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setTimestamp: "Mutable 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
Mutable setTimestamp: "Mutable 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  original: "Mutable 2024-03-31 03:00:00.000000 Europe\/Amsterdam +02:00"
  errors: false
Mutable setTimestamp float: "Mutable 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
Mutable setTimestamp float: "Mutable 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  original: "Mutable 1970-01-01 01:00:01.000000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setMicrosecond: "Mutable 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
Mutable setMicrosecond: "Mutable 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-30 02:30:00.000042 Europe\/Amsterdam +01:00"
  errors: false
Mutable setMicrosecond range: "DateRangeError: DateTime::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
Mutable setMicrosecond range: "DateRangeError: DateTime::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable setTimezone: "Mutable 2024-03-29 21:30:00.250000 America\/New_York -04:00"
Mutable setTimezone: "Mutable 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  original: "Mutable 2024-03-29 21:30:00.250000 America\/New_York -04:00"
  errors: false
Mutable setTimezone fixed: "Mutable 2024-03-30 07:00:00.250000 +05:30 +05:30"
Mutable setTimezone fixed: "Mutable 2024-03-30 07:00:00.250000 +05:30 +05:30"
  original: "Mutable 2024-03-30 07:00:00.250000 +05:30 +05:30"
  errors: false
Mutable setTimezone abbreviation: "Mutable 2024-03-29 21:30:00.250000 EDT -04:00"
Mutable setTimezone abbreviation: "Mutable 2024-03-29 21:30:00.250000 EDT -04:00"
  original: "Mutable 2024-03-29 21:30:00.250000 EDT -04:00"
  errors: false
Mutable setTimezone wrong: "TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
Mutable setTimezone wrong: "TypeError: DateTime::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable add: "Mutable 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
Mutable add: "Mutable 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Mutable 2024-05-02 05:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
Mutable sub: "Mutable 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
Mutable sub: "Mutable 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  original: "Mutable 2024-03-28 14:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable add special: "Mutable 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
Mutable add special: "Mutable 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  original: "Mutable 2024-04-01 02:30:00.250000 Europe\/Amsterdam +02:00"
  errors: false
Mutable sub special: "DateInvalidOperationException: DateTime::sub(): Only non-special relative time specifications are supported for subtraction"
Mutable sub special: "DateInvalidOperationException: DateTime::sub(): Only non-special relative time specifications are supported for subtraction"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
Mutable add wrong: "TypeError: DateTime::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
Mutable add wrong: "TypeError: DateTime::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
  original: "Mutable 2024-03-30 02:30:00.250000 Europe\/Amsterdam +01:00"
  errors: false
same object: true
same object: true
object(Moment) (7) {
  ["calls"]=>
  int(1)
  ["note"]=>
  string(4) "kept"
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["locale":protected]=>
  string(2) "en"
  ["date"]=>
  string(26) "2024-05-19 07:00:00.000000"
  ["timezone_type"]=>
  int(3)
  ["timezone"]=>
  string(3) "UTC"
}
[[1],1,1,"kept"]
bool(false)
object(Mutable) (5) {
  ["note"]=>
  string(7) "default"
  ["extra"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["date"]=>
  string(26) "2024-01-02 00:00:00.000000"
  ["timezone_type"]=>
  int(3)
  ["timezone"]=>
  string(16) "Europe/Amsterdam"
}
ended 10:00
between
ended 11:00
unready modify: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify month edge: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify weekday: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify time: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify epoch: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify usec: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify empty: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify wrong: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify warning: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready modify int: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTime: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTime two: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTime string: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTime one: "ArgumentCountError: DateTimeImmutable::setTime() expects at least 2 arguments, 1 given"
unready setDate: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setISODate: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTimestamp: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTimestamp float: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setMicrosecond: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setMicrosecond range: "DateRangeError: DateTimeImmutable::setMicrosecond(): Argument #1 ($microsecond) must be between 0 and 999999, 1000000 given"
unready setTimezone: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTimezone fixed: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTimezone abbreviation: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready setTimezone wrong: "TypeError: DateTimeImmutable::setTimezone(): Argument #1 ($timezone) must be of type DateTimeZone, string given"
unready add: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready sub: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready add special: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready sub special: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
unready add wrong: "TypeError: DateTimeImmutable::add(): Argument #1 ($interval) must be of type DateInterval, stdClass given"
timestamp: "Moment 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp float: "Moment 2023-11-14 22:13:20.250000 +00:00 +00:00"
timestamp string: "Moment 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp: "Mutable 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp float: "Mutable 2023-11-14 22:13:20.250000 +00:00 +00:00"
timestamp string: "Mutable 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp: "DateTime 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp float: "DateTime 2023-11-14 22:13:20.250000 +00:00 +00:00"
timestamp string: "DateTime 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp: "DateTimeImmutable 2023-11-14 22:13:20.000000 +00:00 +00:00"
timestamp float: "DateTimeImmutable 2023-11-14 22:13:20.250000 +00:00 +00:00"
timestamp string: "DateTimeImmutable 2023-11-14 22:13:20.000000 +00:00 +00:00"
ended 22:13
timestamp: "Ending 2023-11-14 22:13:20.000000 +00:00 +00:00"
ended 22:13
timestamp float: "Ending 2023-11-14 22:13:20.250000 +00:00 +00:00"
ended 22:13
timestamp string: "Ending 2023-11-14 22:13:20.000000 +00:00 +00:00"
offset UTC: [0,0]
offset Europe/Amsterdam: [7200,3600]
offset +02:00: [7200,7200]
offset -03:30: [-12600,-12600]
offset EST: [-18000,-18000]
offset EDT: [-14400,-14400]
offset unready: "DateObjectError: Object of type Unready (inheriting DateTimeImmutable) has not been correctly initialized by calling parent::__construct() in its constructor"
offset wrong: "TypeError: DateTimeZone::getOffset(): Argument #1 ($datetime) must be of type DateTimeInterface, stdClass given"
SEPT 5: {"year":false,"month":9,"day":5,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
Sept. 5: {"year":false,"month":9,"day":5,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
september 5: {"year":false,"month":9,"day":5,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
sep 5: {"year":false,"month":9,"day":5,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
5 IX 2024: {"year":2024,"month":9,"day":5,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
5 viii 2024: {"year":false,"month":false,"day":false,"hour":20,"minute":24,"second":0,"fraction":false,"warnings":[],"errors":{"0":"Unexpected character","2":"The timezone could not be found in the database"},"is_localtime":true,"zone_type":0}
XII 2024: {"year":2024,"month":12,"day":1,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
mon: {"year":false,"month":false,"day":false,"hour":0,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":1}}
Mondays: {"year":false,"month":false,"day":false,"hour":0,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":1}}
months: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
+2 mons: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":true,"zone_type":2,"zone":-21600,"is_dst":false,"tz_abbr":"S","relative":{"year":0,"month":0,"day":7,"hour":0,"minute":0,"second":0,"weekday":1}}
+1 month: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":1,"day":0,"hour":0,"minute":0,"second":0}}
+3 secs: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":3}}
-2 weekdays: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekdays":-2}}
tHird tuesday of may 2024: {"year":2024,"month":5,"day":1,"hour":0,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":14,"hour":0,"minute":0,"second":0,"weekday":2}}
eighth day: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":8,"hour":0,"minute":0,"second":0}}
eight day: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":8,"hour":0,"minute":0,"second":0}}
this week: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":1}}
fifth week: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":{"6":"Double timezone specification"},"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
-0044-03-15: {"year":-44,"month":3,"day":15,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
+12024-01-01: {"year":12024,"month":1,"day":1,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
t1530: {"year":false,"month":false,"day":false,"hour":15,"minute":30,"second":0,"fraction":false,"warnings":[],"errors":[],"is_localtime":false}
T15:30: {"year":false,"month":false,"day":false,"hour":15,"minute":30,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false}
thu 10am: {"year":false,"month":false,"day":false,"hour":10,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":4}}
back of 7pm: {"year":false,"month":false,"day":false,"hour":19,"minute":15,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false}
front of 5: {"year":false,"month":false,"day":false,"hour":4,"minute":45,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false}
4 µs ago: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0}}
2 forthnights: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":28,"hour":0,"minute":0,"second":0}}
wed: {"year":false,"month":false,"day":false,"hour":0,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":3}}
weds: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
may: {"year":false,"month":5,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":{"4":"The parsed date was invalid"},"errors":[],"is_localtime":false}
mayor: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
marching: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":{"6":"Double timezone specification"},"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
second: {"year":false,"month":false,"day":false,"hour":false,"minute":false,"second":false,"fraction":false,"warnings":[],"errors":["The timezone could not be found in the database"],"is_localtime":true,"zone_type":0}
sat sun: {"year":false,"month":false,"day":false,"hour":0,"minute":0,"second":0,"fraction":0,"warnings":[],"errors":[],"is_localtime":false,"relative":{"year":0,"month":0,"day":0,"hour":0,"minute":0,"second":0,"weekday":0}}
