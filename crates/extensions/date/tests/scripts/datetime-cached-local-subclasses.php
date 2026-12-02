<?php

class Carbon extends DateTime {}
class MutableDateLevel1 extends Carbon {}
class MutableDateLevel2 extends MutableDateLevel1 {}
class MutableDateLevel3 extends MutableDateLevel2 {}
class MutableDate extends MutableDateLevel3 {
    public string $label = 'mutable';
}

class CarbonImmutable extends DateTimeImmutable {}
class ImmutableDateLevel1 extends CarbonImmutable {}
class ImmutableDateLevel2 extends ImmutableDateLevel1 {}
class ImmutableDateLevel3 extends ImmutableDateLevel2 {}
class ImmutableDate extends ImmutableDateLevel3 {
    public string $label = 'immutable';
}

function showDate(DateTimeInterface $date): void {
    echo get_class($date), ' ', $date->getTimestamp(), ' ', $date->getOffset(), ' ',
        $date->getMicrosecond(), ' ', $date->getTimezone()->getName(), "\n";
    for ($i = 0; $i < 2; $i++) {
        echo $date->format('Y-m-d\TH:i:s.u\Z'), ' ', $date->format('Y-m-d H:i:s'), "\n";
        echo $date->format('U c r P O u v e I T p'), "\n";
    }
}

$ny = new DateTimeZone('America/New_York');
$lordHowe = new DateTimeZone('Australia/Lord_Howe');
$fixed = new DateTimeZone('+05:30:45');

foreach ([MutableDate::class, ImmutableDate::class] as $class) {
    $source = new $class('2024-11-03 05:59:59.987654 UTC');
    $source->label = 'original';
    $date = clone $source;

    showDate($date);
    $local = $date->setTimezone($ny);
    echo (int) ($local === $date), ' ', $local->label, "\n";
    showDate($local);

    $next = $local->modify('+1 second');
    echo (int) ($next === $local), "\n";
    showDate($next);
    showDate($source);

    $changed = $next->setTimestamp(1712415600)->setTimezone($lordHowe)->setMicrosecond(123);
    showDate($changed);
    $changed = $changed->setTimezone($fixed);
    showDate($changed);
    $encoded = serialize($changed);
    echo $encoded, "\n";

    $restored = unserialize($encoded);
    showDate($restored);
    showDate($restored->modify('+1 day'));
    ob_start();
    var_dump($restored);
    echo preg_replace('/#\d+/', '#', ob_get_clean());
}

$original = new ImmutableDate('2024-03-10 01:59:59.123456 America/New_York');
$converted = MutableDate::createFromImmutable($original);
showDate($converted);
echo (int) ($converted === $converted->modify('+1 second')), "\n";
showDate($converted);
showDate($original);

$original = DateTime::createFromImmutable(new ImmutableDate('2024-03-09 02:30:00 America/New_York'));
$original->setDate(2024, 3, 10);
showDate($original);
$original->setMicrosecond(42);
showDate($original);
$original->setTimezone($ny);
showDate($original);

showDate(ImmutableDate::createFromTimestamp(-0.5)->setTimezone(new DateTimeZone('EDT')));
showDate(MutableDate::createFromFormat('!X-m-d H:i:s.u', '-0005-01-02 03:04:05.001234'));
showDate(MutableDate::createFromTimestamp(PHP_INT_MIN));
showDate(ImmutableDate::createFromTimestamp(PHP_INT_MAX));
