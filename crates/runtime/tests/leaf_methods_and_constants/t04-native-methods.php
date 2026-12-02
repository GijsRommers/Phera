<?php
// Native methods called from PHP code and from a subclass (`parent::`),
// with errors under an error handler, next to the per-request settings of
// mbstring, PCRE, date and JSON.
class Stamp extends DateTime {
    public function raw(string $format): string { return parent::format($format); }
    public function zoned(DateTimeZone $zone): static { parent::setTimezone($zone); return $this; }
}
set_error_handler(function ($severity, $message, $file, $line) {
    echo "handler: $message @$line\n";
    return true;
});
$utc = new DateTimeZone('UTC');
$amsterdam = new DateTimeZone('Europe/Amsterdam');
$date = new DateTime('2024-03-31 00:30:00', $utc);
$stamp = new Stamp('2024-10-27 00:30:00', $utc);
$immutable = new DateTimeImmutable('2024-01-31 12:00:00', $utc);
$out = [];
for ($i = 0; $i < 2000; $i++) {
    $zone = $i % 2 ? $amsterdam : $utc;
    $date->setTimezone($zone);
    $out[$i % 4] = [$date->format('Y-m-d H:i:s T'), $stamp->zoned($zone)->raw(DATE_ATOM),
        $immutable->modify('+1 month')->format('Y-m-d'), $date->getOffset()];
}
var_export($out); echo "\n";
try { var_dump($date->modify('not a date')); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $unused = $immutable->modify('not a date either'); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $date->format(); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }
try { $date->setTimezone('UTC'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo $stamp->raw(''), "|\n";

// Request settings that natives read on every call.
$text = 'héllo wörld';
for ($round = 0; $round < 3; $round++) {
    echo mb_internal_encoding(), ' ', mb_strlen($text), ' ', mb_substr($text, 1, 4), "\n";
    mb_internal_encoding($round === 0 ? '8bit' : 'UTF-8');
}
ini_set('pcre.backtrack_limit', '10');
var_dump(preg_match('/(a+)+b/', str_repeat('a', 30) . 'c'), preg_last_error(), preg_last_error_msg());
ini_restore('pcre.backtrack_limit');
var_dump(preg_match('/(a+)+b/', 'aab'), preg_last_error());
$pattern = '(\d+)';
for ($i = 0; $i < 3; $i++) { var_dump(preg_match('/^' . $pattern . '/', "{$i}23", $m), $m); }
var_dump(json_decode('{'), json_last_error(), json_last_error_msg(), json_decode('[1]'), json_last_error());
date_default_timezone_set('Asia/Tokyo');
echo date_default_timezone_get(), ' ', (new DateTime('@0'))->setTimezone(new DateTimeZone(date_default_timezone_get()))->format('H'), "\n";
var_dump(DateTime::createFromFormat('Y-m-d', 'nope'), DateTime::getLastErrors()['errors'] ?? null);
