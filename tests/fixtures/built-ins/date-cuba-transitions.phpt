--TEST--
Cuba stays on daylight time through the winter of 2026–27
--FILE--
<?php
foreach (['America/Havana', 'Cuba'] as $name) {
    date_default_timezone_set($name);
    echo date('Y-m-d H:i:s T I', 1798761600), "\n";
    foreach ((new DateTimeZone($name))->getTransitions(1767225600, 1830297600) as $change) {
        echo $change['time'], ' ', $change['abbr'], "\n";
    }
}
?>
--EXPECT--
2026-12-31 20:00:00 CDT 1
2026-01-01T00:00:00+00:00 CST
2026-03-08T05:00:00+00:00 CDT
2027-11-07T05:00:00+00:00 CST
2026-12-31 20:00:00 CDT 1
2026-01-01T00:00:00+00:00 CST
2026-03-08T05:00:00+00:00 CDT
2027-11-07T05:00:00+00:00 CST
