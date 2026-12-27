<?php
// Objects for built-in functions and methods that name a class: every call
// site runs more than once, so the later rounds go through what the first
// one remembered.
namespace App;

use DateInterval, DateTime, DateTimeImmutable, DateTimeZone, Throwable;

class MyDate extends DateTime {
    public static array $log = [];
    function __destruct() { self::$log[] = 'gone ' . $this->getTimestamp(); }
    function format(string $f): string { return 'mine:' . parent::format($f); }
}
class Loud { function __construct(public string $n) {} function __destruct() { echo "gone {$this->n}\n"; } }
class Items implements \IteratorAggregate {
    function __construct(private array $items) {}
    function getIterator(): \Iterator { echo '<'; yield from $this->items; echo '>'; }
}
class Text { function __toString(): string { echo '(text)'; return 'Y'; } }

function attempt(string $what, callable $f): void {
    try { $v = $f(); echo "$what: ", json_encode($v), "\n"; }
    catch (Throwable $e) {
        $frames = [];
        foreach ($e->getTrace() as $frame) {
            $frames[] = ($frame['class'] ?? '') . ($frame['type'] ?? '') . preg_replace('/\{closure.*/', '{closure}', $frame['function'])
                . '(' . implode(',', array_map('get_debug_type', $frame['args'] ?? [])) . ')';
        }
        echo "$what: ", get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), ' ', implode(' < ', array_slice($frames, 0, 2)), "\n";
    }
}
function show(?DateTimeZone $zone) { return $zone?->getName(); }

date_default_timezone_set('UTC');
set_error_handler(function ($no, $text, $file, $line) {
    $called = debug_backtrace()[1] ?? [];
    echo "[$text @$line ", preg_replace('/\{closure.*/', '{closure}', $called['function']), "]\n";
    return true;
});

$date = new DateTime('2026-01-31 10:00');
$fixed = new DateTimeImmutable('2026-03-01 09:30');
$mine = new MyDate('2025-12-27');
$step = new DateInterval('P1D');
$zone = new DateTimeZone('Europe/Brussels');
$other = new Loud('kept');
$hash = hash_init('sha256');

foreach ([1, 2, 3] as $round) {
    echo "round $round\n";
    // the class, one below it, one that only shares the interface
    attempt('format', fn() => [date_format($date, 'Y-m-d'), date_format($fixed, 'H:i'), date_format($mine, 'Y')]);
    attempt('diff', fn() => [date_diff($date, $fixed)->days, date_diff($mine, $date)->days, \date_diff($fixed, $mine)->invert]);
    attempt('add', fn() => date_add($date, $step)->format('m-d'));
    attempt('add below', fn() => get_class(date_add($mine, $step)) . $mine->format('d'));
    attempt('same object', fn() => date_add($date, $step) === $date);
    attempt('timestamp', fn() => [date_timestamp_get($date), date_timestamp_get($mine), date_offset_get($fixed)]);
    attempt('zone', fn() => [timezone_name_get($zone), timezone_offset_get($zone, $fixed), timezone_name_get(date_timezone_get($date))]);
    attempt('interval', fn() => date_interval_format($step, '%d %a'));
    attempt('set zone', fn() => date_timezone_set($mine, $zone)->getTimezone()->getName());
    // what a parameter refuses
    attempt('fixed for add', fn() => date_add($fixed, $step));
    attempt('other object', fn() => date_format($other, 'Y'));
    attempt('object second', fn() => date_diff($date, $other));
    attempt('both wrong', fn() => date_diff($other, $other));
    attempt('null', fn() => date_format(null, 'Y'));
    attempt('text', fn() => date_format('2026-01-01', 'Y'));
    attempt('array', fn() => date_timestamp_get([$date]));
    attempt('too few', fn() => date_format($date));
    attempt('too many', fn() => date_format($date, 'Y', 1));
    attempt('object for text', fn() => date_format($date, new Text));
    attempt('object without text', fn() => date_format($date, $other));
    attempt('unknown variable', fn() => date_format($nothing, 'Y'));
    attempt('unknown format', fn() => date_format($date, $nothing));
    // other ways to write the call
    attempt('named', fn() => date_format(format: 'Y', object: $fixed));
    attempt('spread', fn() => date_format(...[$fixed, 'm']));
    attempt('by name', fn() => ('date_format')($fixed, 'd'));
    attempt('called', fn() => call_user_func('date_format', $fixed, 'd') . \call_user_func_array(date_diff(...), [$fixed, $date])->invert);
    attempt('reference', function () use ($fixed) { $r = &$fixed; return date_format($r, 'Y') . date_timestamp_get($r); });
    attempt('mapped', fn() => array_map('date_timestamp_get', [$fixed, $date]));
    // the scalar arguments next to an object are still converted
    attempt('number for text', fn() => date_format($fixed, 7));
    attempt('text for number', fn() => date_timestamp_set(clone $date, '86400')->format('Y-m-d'));
    attempt('fraction', fn() => date_timestamp_set(clone $date, 1.5)->format('U'));
    attempt('null for number', fn() => date_timestamp_set(clone $date, null)->format('U'));
    attempt('words for number', fn() => date_timestamp_set(clone $date, 'soon'));
    attempt('defaults', fn() => date_time_set(clone $date, 5, 6)->format('H:i:s'));
    attempt('set date', fn() => date_date_set(clone $date, 2020, 2, 30)->format('Y-m-d'));
    attempt('modify', fn() => date_modify(clone $date, '+1 month')->format('Y-m-d'));
    attempt('modify wrong', fn() => date_modify(clone $date, 'nonsense'));
    // methods with such parameters
    attempt('method', fn() => [$date->diff($fixed)->days, $fixed->diff($mine)->invert, $fixed->add($step)->format('d'), $zone->getOffset($date)]);
    attempt('method wrong', fn() => $date->diff($other));
    attempt('method null', fn() => $date->diff(null));
    attempt('method below', fn() => $fixed->setTimezone(new class('Asia/Tokyo') extends DateTimeZone {})->format('H:i e'));
    attempt('method fixed', fn() => $fixed->sub($date));
    attempt('user function', fn() => [show($zone), show(null)]);
    // built-ins that only ask for an object, and those that run PHP code
    attempt('object', fn() => [get_class($other), spl_object_id($other) === spl_object_id($other), get_object_vars($other), method_exists($mine, 'format'), property_exists($other, 'n')]);
    attempt('not an object', fn() => spl_object_id(5));
    attempt('count', fn() => [count(new \ArrayObject([1, 2])), sizeof(new \SplObjectStorage)]);
    attempt('count wrong', fn() => count($other));
    attempt('iterate', fn() => [iterator_to_array(new Items([1, 'a' => 2])), iterator_count(new Items([3])), iterator_to_array([5])]);
    attempt('iterate wrong', fn() => iterator_to_array($other));
    attempt('apply', fn() => iterator_apply($i = new \ArrayIterator([1, 2]), function () use (&$i) { echo count(debug_backtrace()[1]['args']), ' '; return true; }));
    attempt('storage', function () use ($other, $date) {
        $s = new \SplObjectStorage;
        $s[$other] = 1; $s[$date] = 2; $s->offsetUnset($date);
        return [$s->offsetExists($other), $s->offsetExists($date), $s[$other], count($s)];
    });
    attempt('hash', function () use ($hash, $round) {
        hash_update($hash, "part $round");
        return hash_final(hash_copy($hash));
    });
    attempt('hash wrong', fn() => hash_update($other = new \stdClass, 'x'));
    attempt('hash closed', function () { $h = hash_init('crc32b'); hash_update($h, 'a'); return hash_final($h) . hash_update($h, 'b'); });
    // an object that only the call holds goes when the call is done
    attempt('temporary', fn() => date_timestamp_get(new MyDate("@$round")) . implode(MyDate::$log));
    attempt('temporary wrong', fn() => date_timestamp_get(new Loud("passed $round")));
    attempt('temporary object', fn() => get_class(new Loud("asked $round")));
    attempt('log', function () { $log = MyDate::$log; MyDate::$log = []; return $log; });
    echo "--\n";
}
