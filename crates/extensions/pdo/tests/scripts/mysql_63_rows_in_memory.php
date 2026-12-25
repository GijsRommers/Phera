<?php
$dsn = 'mysql:host=127.0.0.1;port=33069;dbname=phera_test'; $quote = '`';
require __DIR__ . '/server_rows.inc';
$db = new PDO($dsn, 'phera', 'phera', [Pdo\Mysql::ATTR_USE_BUFFERED_QUERY => false]);
$sql = 'SELECT 1 AS a UNION ALL SELECT 2 UNION ALL SELECT 3 UNION ALL SELECT 4';
show('from the server', function () use ($db, $sql) {
    $s = $db->query($sql); $rows = [$s->fetch(PDO::FETCH_ASSOC), $s->fetchColumn()];
    try { $db->query('SELECT 1'); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
    return [...$rows, $s->fetchAll(PDO::FETCH_NUM), $s->fetch(), $db->query('SELECT 5')->fetchColumn()];
});
show('closed early', function () use ($db, $sql) {
    $s = $db->query($sql); $s->fetch(); $s->closeCursor();
    return $db->query('SELECT 6')->fetchColumn();
});
show('character set', fn() => (new PDO("$dsn;charset=latin1", 'phera', 'phera'))->query('SELECT @@character_set_client, @@character_set_results')->fetch(PDO::FETCH_NUM));
show('no such character set', fn() => new PDO("$dsn;charset=nope", 'phera', 'phera'));
