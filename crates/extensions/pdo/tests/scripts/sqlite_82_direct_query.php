<?php
$db = new PDO('sqlite::memory:');
$s = $db->query('SELECT :a AS v, 2 AS v UNION ALL SELECT 3, 4');
var_dump($s->fetch(PDO::FETCH_ASSOC), $s->fetch(PDO::FETCH_NUM));
$s->closeCursor();
$value = 5;
$s->bindParam(':a', $value, PDO::PARAM_INT);
foreach ([6, 7] as $value) {
    $s->execute();
    var_dump($s->fetchAll(PDO::FETCH_NUM));
}
foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING, PDO::ERRMODE_EXCEPTION] as $mode) {
    $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
    set_error_handler(function ($level, $message) { echo $message, "\n"; });
    try {
        var_dump($db->query('SELECT abs(-9223372036854775808)'));
    } catch (PDOException $e) {
        echo $e->getMessage(), "\n";
    }
    restore_error_handler();
    var_dump($db->errorInfo(), $db->query('SELECT 42')->fetchColumn());
}
