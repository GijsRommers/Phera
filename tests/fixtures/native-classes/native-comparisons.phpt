--TEST--
Objects with a native comparison keep their order, warnings and errors in every operator
--FILE--
<?php
class Appointment extends DateTimeImmutable {}
class Broken extends DateTime { public function __construct() {} }
class Plain { public function __construct(public mixed $value) {} }
enum Suit { case Hearts; }
set_error_handler(function ($level, $message) { echo "{{$message}} "; return true; });

$values = [
    'utc' => new DateTime('2026-01-01 UTC'),
    'brussels' => new DateTimeImmutable('2026-01-01 01:00 Europe/Brussels'),
    'micro' => new Appointment('2026-01-01 00:00:00.000001 UTC'),
    'broken' => new Broken,
    'zone' => new DateTimeZone('UTC'),
    'offset' => new DateTimeZone('+01:00'),
    'interval' => new DateInterval('P1D'),
    'plain' => new Plain(new DateTime('2026-01-01 UTC')),
    'same' => new Plain(new DateTimeImmutable('2026-01-01 UTC')),
    'enum' => Suit::Hearts,
];

function answer(callable $compare): string {
    try {
        return json_encode($compare());
    } catch (Throwable $error) {
        return get_class($error) . ' on line ' . $error->getLine();
    }
}

function branch(object $left, object $right): string {
    if ($left < $right) return 'less';
    if ($left == $right) return 'equal';
    if ($left > $right) return 'greater';
    return 'unordered';
}

// The second round runs warm.
for ($round = 0; $round < 2; $round++) {
    ob_start();
    foreach ($values as $name => $left) {
        foreach ($values as $other => $right) {
            echo "$name $other: ", implode(' ', [
                answer(fn() => $left == $right),
                answer(fn() => $left != $right),
                answer(fn() => $left < $right),
                answer(fn() => $left <= $right),
                answer(fn() => $left > $right),
                answer(fn() => $left >= $right),
                answer(fn() => $left <=> $right),
                answer(fn() => branch($left, $right)),
            ]), "\n";
        }
    }
    $output = ob_get_clean();
    echo $round ? var_export($output === $first, true) . "\n" : $first = $output;
}

// The answer replaces an operand, which is then released.
$date = new DateTime('2026-01-01 UTC');
$watch = WeakReference::create($date);
$date = $date < new DateTime('2027-01-01 UTC');
var_dump($date, $watch->get());
--EXPECT--
utc utc: true false false true false true 0 "equal"
utc brussels: true false false true false true 0 "equal"
utc micro: false true true true false false -1 "less"
utc broken: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
utc zone: false true false false false false 1 "unordered"
utc offset: false true false false false false 1 "unordered"
utc interval: false true false false false false 1 "unordered"
utc plain: false true false false false false 1 "unordered"
utc same: false true false false false false 1 "unordered"
utc enum: false true false false false false 1 "unordered"
brussels utc: true false false true false true 0 "equal"
brussels brussels: true false false true false true 0 "equal"
brussels micro: false true true true false false -1 "less"
brussels broken: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
brussels zone: false true false false false false 1 "unordered"
brussels offset: false true false false false false 1 "unordered"
brussels interval: false true false false false false 1 "unordered"
brussels plain: false true false false false false 1 "unordered"
brussels same: false true false false false false 1 "unordered"
brussels enum: false true false false false false 1 "unordered"
micro utc: false true false false true true 1 "greater"
micro brussels: false true false false true true 1 "greater"
micro micro: true false false true false true 0 "equal"
micro broken: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
micro zone: false true false false false false 1 "unordered"
micro offset: false true false false false false 1 "unordered"
micro interval: false true false false false false 1 "unordered"
micro plain: false true false false false false 1 "unordered"
micro same: false true false false false false 1 "unordered"
micro enum: false true false false false false 1 "unordered"
broken utc: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
broken brussels: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
broken micro: DateObjectError on line 42 DateObjectError on line 43 DateObjectError on line 44 DateObjectError on line 45 DateObjectError on line 46 DateObjectError on line 47 DateObjectError on line 48 DateObjectError on line 30
broken broken: true false false true false true 0 "equal"
broken zone: false true false false false false 1 "unordered"
broken offset: false true false false false false 1 "unordered"
broken interval: false true false false false false 1 "unordered"
broken plain: false true false false false false 1 "unordered"
broken same: false true false false false false 1 "unordered"
broken enum: false true false false false false 1 "unordered"
zone utc: false true false false false false 1 "unordered"
zone brussels: false true false false false false 1 "unordered"
zone micro: false true false false false false 1 "unordered"
zone broken: false true false false false false 1 "unordered"
zone zone: true false false true false true 0 "equal"
zone offset: DateException on line 42 DateException on line 43 DateException on line 44 DateException on line 45 DateException on line 46 DateException on line 47 DateException on line 48 DateException on line 30
zone interval: false true false false false false 1 "unordered"
zone plain: false true false false false false 1 "unordered"
zone same: false true false false false false 1 "unordered"
zone enum: false true false false false false 1 "unordered"
offset utc: false true false false false false 1 "unordered"
offset brussels: false true false false false false 1 "unordered"
offset micro: false true false false false false 1 "unordered"
offset broken: false true false false false false 1 "unordered"
offset zone: DateException on line 42 DateException on line 43 DateException on line 44 DateException on line 45 DateException on line 46 DateException on line 47 DateException on line 48 DateException on line 30
offset offset: true false false true false true 0 "equal"
offset interval: false true false false false false 1 "unordered"
offset plain: false true false false false false 1 "unordered"
offset same: false true false false false false 1 "unordered"
offset enum: false true false false false false 1 "unordered"
interval utc: false true false false false false 1 "unordered"
interval brussels: false true false false false false 1 "unordered"
interval micro: false true false false false false 1 "unordered"
interval broken: false true false false false false 1 "unordered"
interval zone: false true false false false false 1 "unordered"
interval offset: false true false false false false 1 "unordered"
interval interval: true false false true false true 0 "equal"
interval plain: false true false false false false 1 "unordered"
interval same: false true false false false false 1 "unordered"
interval enum: false true false false false false 1 "unordered"
plain utc: false true false false false false 1 "unordered"
plain brussels: false true false false false false 1 "unordered"
plain micro: false true false false false false 1 "unordered"
plain broken: false true false false false false 1 "unordered"
plain zone: false true false false false false 1 "unordered"
plain offset: false true false false false false 1 "unordered"
plain interval: false true false false false false 1 "unordered"
plain plain: true false false true false true 0 "equal"
plain same: true false false true false true 0 "equal"
plain enum: false true false false false false 1 "unordered"
same utc: false true false false false false 1 "unordered"
same brussels: false true false false false false 1 "unordered"
same micro: false true false false false false 1 "unordered"
same broken: false true false false false false 1 "unordered"
same zone: false true false false false false 1 "unordered"
same offset: false true false false false false 1 "unordered"
same interval: false true false false false false 1 "unordered"
same plain: true false false true false true 0 "equal"
same same: true false false true false true 0 "equal"
same enum: false true false false false false 1 "unordered"
enum utc: false true false false false false 1 "unordered"
enum brussels: false true false false false false 1 "unordered"
enum micro: false true false false false false 1 "unordered"
enum broken: false true false false false false 1 "unordered"
enum zone: false true false false false false 1 "unordered"
enum offset: false true false false false false 1 "unordered"
enum interval: false true false false false false 1 "unordered"
enum plain: false true false false false false 1 "unordered"
enum same: false true false false false false 1 "unordered"
enum enum: true false false true false true 0 "equal"
true
bool(true)
NULL
