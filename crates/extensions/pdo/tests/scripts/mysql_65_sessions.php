<?php
ini_set('memory_limit', '512M');
// What a connection starts with, what it keeps, and what ends it.
$dsn = 'mysql:host=127.0.0.1;port=33069;dbname=phera_test';
set_error_handler(function ($level, $message) { echo "  [$level] $message\n"; return true; });
$try = function (string $what, callable $f) {
    echo $what, ': ';
    try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', json_encode($e->getCode()), ' ', $e->getMessage(), ' ', json_encode($e->errorInfo ?? null), "\n"; }
};
$session = 'SELECT @@character_set_client, @@character_set_connection, @@character_set_results, @@collation_connection, @@autocommit, @@sql_mode, DATABASE()';
$connect = fn (string $more = '', array $options = []) => new PDO($dsn . $more, 'phera', 'phera', $options);
foreach (['', ';charset=utf8mb4', ';charset=UTF8MB4', ';charset=utf8', ';charset=utf8mb3', ';charset=latin1', ';charset=ascii', ';charset=binary', ';charset=gbk', ';charset=', ';charset=nothing', ";charset=utf8mb4'"] as $charset) {
    $try("charset $charset", fn () => $connect($charset)->query($session)->fetch(PDO::FETCH_NUM));
}
foreach ([PDO::ATTR_AUTOCOMMIT => false, Pdo\Mysql::ATTR_IGNORE_SPACE => true, Pdo\Mysql::ATTR_COMPRESS => true, Pdo\Mysql::ATTR_INIT_COMMAND => "SET sql_mode = 'ANSI_QUOTES'"] as $option => $value) {
    $try("option $option", fn () => $connect(';charset=utf8mb4', [$option => $value])->query($session)->fetch(PDO::FETCH_NUM));
}
// A persistent connection is used again, with the session of a new one
for ($i = 0; $i < 3; $i++) {
    $db = $connect(';charset=utf8mb4', [PDO::ATTR_PERSISTENT => true]);
    $try('persistent', fn () => $db->query('SELECT DATABASE(), @@collation_connection')->fetch(PDO::FETCH_NUM));
    $db->query('SELECT 1')->fetchAll();
    $db = null;
}
$db = $connect(';charset=utf8mb4');
$try('client', fn () => $db->getAttribute(PDO::ATTR_CLIENT_VERSION));
$try('server', fn () => $db->getAttribute(PDO::ATTR_SERVER_VERSION) === $db->query('SELECT VERSION()')->fetchColumn());
$try('status', fn () => $db->getAttribute(PDO::ATTR_CONNECTION_STATUS));
$try('info', fn () => preg_replace('/[\d.]+/', 'N', $db->getAttribute(PDO::ATTR_SERVER_INFO)));
// Failures to connect
$try('wrong password', fn () => new PDO($dsn, 'phera', 'wrong'));
$try('no password', fn () => new PDO($dsn, 'phera'));
$try('no user', fn () => new PDO($dsn, 'nobody', 'x'));
$try('no database', fn () => new PDO('mysql:host=127.0.0.1;port=33069;dbname=not_there', 'phera', 'phera'));
$try('refused', fn () => new PDO('mysql:host=127.0.0.1;port=1', 'phera', 'phera'));
$try('no socket', fn () => new PDO('mysql:unix_socket=/nowhere/mysql.sock', 'phera', 'phera'));
$try('no host', function () { try { new PDO('mysql:host=phera.invalid', 'a', 'b'); } catch (PDOException $e) { return [$e->getCode(), str_starts_with($e->getMessage(), 'SQLSTATE[HY000] [2002] php_network_getaddresses: getaddrinfo for phera.invalid failed: ')]; } });
// A connection that the server ends
foreach ([true, false] as $emulate) {
    $db = $connect('', [PDO::ATTR_EMULATE_PREPARES => $emulate]);
    $s = $db->prepare('SELECT ?'); $s->execute([1]); $s->fetchAll();
    $id = $db->query('SELECT CONNECTION_ID()')->fetchColumn();
    $connect()->exec("KILL $id");
    usleep(50000);
    @$try('killed', fn () => $db->query('SELECT 1')->fetchColumn());
    @$try('killed again', fn () => $db->query('SELECT 1')->fetchColumn());
    @$try('killed statement', fn () => $s->execute([2]));
}
// Commands larger than one packet, and one that the server does not take
foreach ([[], [Pdo\Mysql::ATTR_COMPRESS => true]] as $options) foreach ([true, false] as $emulate) {
    $db = $connect('', $options + [PDO::ATTR_EMULATE_PREPARES => $emulate]);
    foreach ([16777210 - 17, 16777215, 17000000, 34000000] as $length) {
        $text = str_repeat('0123456789abcdef', intdiv($length, 16)) . str_repeat('x', $length % 16);
        $s = $db->prepare('SELECT ? AS a, 1 AS b');
        $try("large $length", function () use ($s, $text) { $s->execute([$text]); $row = $s->fetch(PDO::FETCH_NUM); return [$row[0] === $text, $row[1]]; });
        $s = null;
    }
    $text = '';
}
$db = $connect();
$limit = (int) $db->query('SELECT @@max_allowed_packet')->fetchColumn();
$short = strlen($db->query("SELECT REPEAT('a', 1000)")->fetchColumn());
$try('too large for the server', fn () => $db->query("SELECT REPEAT('a', $limit + 1)")->fetchColumn());
$try('still there', fn () => [$short, $db->query('SELECT 1')->fetchColumn()]);
// The server may ask for a file only when PHP allows it
$db->exec('CREATE TEMPORARY TABLE no_file (a TEXT)');
$try('file', fn () => $db->exec("LOAD DATA LOCAL INFILE '" . __FILE__ . "' INTO TABLE no_file"));
$try('after the file', fn () => $db->query('SELECT COUNT(*) FROM no_file')->fetchColumn());
// Errors in the middle of rows
foreach ([true, false] as $emulate) {
    $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
    $db->exec('CREATE TEMPORARY TABLE IF NOT EXISTS numbers (n INT)'); $db->exec('TRUNCATE numbers'); $db->exec('INSERT INTO numbers VALUES (1), (2), (0)');
    $try('error between rows', function () use ($db) { $s = $db->prepare('SELECT IF(n = 0, (SELECT 1 UNION SELECT 2), n) FROM numbers'); $s->execute(); return $s->fetchAll(PDO::FETCH_NUM); });
    $try('goes on', fn () => $db->query('SELECT 3')->fetchColumn());
}
// lastInsertId() and rowCount() after each kind of statement
$db->exec('CREATE TEMPORARY TABLE ids (id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY, v INT)');
foreach (['INSERT INTO ids (v) VALUES (1), (2)', 'SELECT * FROM ids', 'UPDATE ids SET v = 9', 'UPDATE ids SET v = 9', "INSERT INTO ids VALUES (18446744073709551610, 1)", 'DELETE FROM ids WHERE id = 1', 'SELECT LAST_INSERT_ID(77)', 'DO 1', 'UPDATE ids SET v = LAST_INSERT_ID(5)'] as $sql) foreach ([true, false] as $emulate) {
    $db->setAttribute(PDO::ATTR_EMULATE_PREPARES, $emulate);
    $try($sql, function () use ($db, $sql) { $s = $db->prepare($sql); $s->execute(); return [$s->rowCount(), $s->columnCount(), $db->lastInsertId(), $db->inTransaction()]; });
}
