<?php

// A MySQL session set up before the snapshot by every call that runs a
// statement. An INSERT beside a SET runs once, in the boot.

$dsn = 'mysql:host=127.0.0.1;port=33069;dbname=phera_test';
$native = [PDO::ATTR_EMULATE_PREPARES => false];
$table = 'phera_boot_runs';
mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT);

$pdo = [];
$pdo['exec'] = new PDO($dsn, 'phera', 'phera');
$pdo['exec']->exec("CREATE TABLE IF NOT EXISTS $table (id INT)");
$pdo['exec']->exec("SET @a = 'exec; not two'; SET SESSION time_zone = '+01:00'; DELETE FROM $table");
$pdo['exec']->exec("INSERT INTO $table VALUES (1); /*!40101 SET @b = 2 */");
$pdo['query'] = new PDO($dsn, 'phera', 'phera');
$pdo['query']->query('SET NAMES latin1');
$pdo['query']->query("SET @a = 1, @b = 'b'");
$pdo['prepare'] = new PDO($dsn, 'phera', 'phera');
$pdo['prepare']->prepare("SET SESSION time_zone = ?")->execute(['+02:00']);
$statement = $pdo['prepare']->prepare('SET @a = :a, @b = :b');
$statement->execute(['a' => 'first', 'b' => null]);
$statement->execute(['a' => "it's; \\ second", 'b' => 'ü']);
$pdo['native'] = new PDO($dsn, 'phera', 'phera', $native);
$pdo['native']->prepare("SET SESSION time_zone = '+03:00'")->execute();
$statement = $pdo['native']->prepare('SET @a = ?, @b = ?');
$statement->bindValue(1, 5, PDO::PARAM_INT);
$statement->bindValue(2, "it's; \\ native");
$statement->execute();
$pdo['native']->prepare('SET SESSION sql_mode = ?')->execute(['ANSI_QUOTES']);
unset($statement);

$connect = fn () => new mysqli('127.0.0.1', 'phera', 'phera', 'phera_test', 33069);
$mysqli = [];
$mysqli['query'] = $connect();
$mysqli['query']->query("SET @a = 'query', time_zone = '+04:00'");
$mysqli['query']->real_query('SET @b = 4');
$mysqli['prepare'] = $connect();
$statement = $mysqli['prepare']->prepare("SET SESSION time_zone = '+05:00'");
$statement->execute();
$statement = $mysqli['prepare']->prepare('SET @a = ?, @b = ?');
$a = "it's; \\ bound";
$b = 5;
$statement->bind_param('si', $a, $b);
$statement->execute();
unset($statement);
$mysqli['execute_query'] = $connect();
$mysqli['execute_query']->execute_query('SET @a = ?, @b = 6', ['executed']);

if (function_exists('Phera\snapshot')) {
    Phera\snapshot();
}

$session = 'SELECT @a AS a, @b AS b, @@session.time_zone AS zone, @@session.sql_mode AS mode,
    @@session.character_set_client AS charset';
foreach ($pdo as $way => $connection) {
    $row = $connection->query($session)->fetch(PDO::FETCH_ASSOC);
    echo $way, ' ', json_encode($row, JSON_INVALID_UTF8_SUBSTITUTE), "\n";
}
foreach ($mysqli as $way => $connection) {
    echo $way, ' ', json_encode($connection->query($session)->fetch_assoc()), "\n";
}
echo $pdo['exec']->query("SELECT count(*) FROM $table")->fetchColumn(), "\n";
