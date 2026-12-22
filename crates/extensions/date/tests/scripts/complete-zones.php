<?php
foreach (['UTC', 'GMT', 'EDT', 'Europe/Brussels', 'America/New_York', 'Asia/Kathmandu'] as $zone) {
    foreach (['2024-03-31 02:15:00', '2024-10-27 02:15:00', '2024-11-03 01:45:00',
              '2024-02-29 12:00:00', '2023-02-29 12:00:00'] as $date) {
        $text = "$date $zone";
        foreach ([new DateTime($text), new DateTimeImmutable($text, new DateTimeZone('Asia/Tokyo'))] as $d) {
            echo $d->format('U u P e T'), "\n";
            var_dump($d->getLastErrors());
        }
    }
}
foreach (['Bad/Region', 'UTC UTC', 'tomorrow', 'UTC +1 day'] as $suffix) {
    try {
        echo (new DateTimeImmutable("2024-06-03 02:05:12 $suffix"))->format('c'), "\n";
    } catch (Throwable $e) {
        echo $e->getMessage(), "\n";
    }
}
