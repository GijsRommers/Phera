<?php

// A PostgreSQL session set up before the snapshot by every call that runs a
// statement. An INSERT beside a SET runs once, in the boot.

$dsn = 'pgsql:host=127.0.0.1;port=54329;dbname=phera_test';
$table = 'phera_boot_runs';

$pdo = [];
$pdo['exec'] = new PDO($dsn, 'phera', 'phera');
$pdo['exec']->exec("CREATE TABLE IF NOT EXISTS $table (id INT)");
$pdo['exec']->exec("DELETE FROM $table; SET a.a = $$ exec; not two $$; INSERT INTO $table VALUES (1)");
$pdo['query'] = new PDO($dsn, 'phera', 'phera');
$pdo['query']->query("SET search_path TO pg_catalog, public");
$pdo['prepare'] = new PDO($dsn, 'phera', 'phera');
$statement = $pdo['prepare']->prepare("SET TIME ZONE 'Europe/Amsterdam'");
$statement->execute();
$statement->execute();
$pdo['emulated'] = new PDO($dsn, 'phera', 'phera', [PDO::ATTR_EMULATE_PREPARES => true]);
$pdo['emulated']->prepare('SET a.a = ?')->execute(["it's; \\ emulated"]);
$pdo['reset'] = new PDO($dsn, 'phera', 'phera');
$pdo['reset']->exec("SET TIME ZONE 'Asia/Tokyo'");
$pdo['reset']->exec('SET search_path TO pg_catalog');
$pdo['reset']->exec('RESET search_path');
$pdo['reset']->exec('DISCARD ALL');
$pdo['reset']->exec("SET search_path TO public; RESET search_path");
$pdo['rolled back'] = new PDO($dsn, 'phera', 'phera');
$pdo['rolled back']->exec("SET a.a = 'before'");
$pdo['rolled back']->beginTransaction();
$pdo['rolled back']->exec("SET a.a = 'inside'");
$pdo['rolled back']->rollBack();
unset($statement);

$connect = fn () => pg_connect(
    'host=127.0.0.1 port=54329 dbname=phera_test user=phera password=phera',
    PGSQL_CONNECT_FORCE_NEW,
);
$pgsql = [];
$pgsql['query'] = $connect();
pg_query($pgsql['query'], "SET a.a = 'query'; SELECT 1");
$pgsql['params'] = $connect();
pg_query_params($pgsql['params'], 'SET search_path TO pg_catalog', []);
$pgsql['send'] = $connect();
pg_send_query($pgsql['send'], "SET a.a = 'sent'");
while (pg_get_result($pgsql['send'])) {
}
pg_send_query($pgsql['send'], 'SET nonsense = 1');
while (pg_get_result($pgsql['send'])) {
}
$pgsql['encoding'] = $connect();
pg_set_client_encoding($pgsql['encoding'], 'LATIN1');

if (function_exists('Phera\snapshot')) {
    Phera\snapshot();
}

// A pooled session knows the name of an earlier setting, without a value.
// A pooled session may know the name of an earlier setting, without a value.
$session = "SELECT nullif(current_setting('a.a', true), '') AS a, current_setting('search_path') AS path,
    current_setting('TimeZone') AS zone, current_setting('client_encoding') AS encoding";
foreach ($pdo as $way => $connection) {
    echo $way, ' ', json_encode($connection->query($session)->fetch(PDO::FETCH_ASSOC)), "\n";
}
foreach ($pgsql as $way => $connection) {
    echo $way, ' ', json_encode(pg_fetch_assoc(pg_query($connection, $session))), "\n";
}
echo $pdo['exec']->query("SELECT count(*) FROM $table")->fetchColumn(), "\n";
