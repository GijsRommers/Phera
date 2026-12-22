<?php
$db = new PDO('sqlite::memory:');
$s = $db->prepare('SELECT typeof(?), ?');
foreach ([14, 3, -1] as $precision) {
    ini_set('precision', (string) $precision);
    foreach ([null, true, false, PHP_INT_MIN, PHP_INT_MAX, 1.234567890123456, -0.0, INF, "a\0b"] as $v) {
        $s->execute([$v, $v]);
        var_dump($s->fetch(PDO::FETCH_NUM));
    }
}
