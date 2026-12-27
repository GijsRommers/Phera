<?php
// The server closes a connection that did nothing for a second. The first use
// after that shows the server's own message, the next one has no connection.

$dsn = 'mysql:host=127.0.0.1;port=33069;dbname=phera_test';
$cases = [];
foreach ([true, false] as $emulate) {
    $open = function () use ($dsn, $emulate) {
        $db = new PDO($dsn, 'phera', 'phera', [PDO::ATTR_EMULATE_PREPARES => $emulate]);
        $db->exec('SET SESSION wait_timeout = 1');
        return $db;
    };
    $cases[] = ['query', $open(), fn($db) => $db->query('SELECT 1')];
    $cases[] = ['exec', $open(), fn($db) => $db->exec('SET @a = 1')];
    $cases[] = ['prepare', $open(), fn($db) => $db->prepare('SELECT ?')];
    $db = $open();
    $statement = $db->prepare('SELECT ?');
    $statement->execute([1]);
    $statement->fetchAll();
    $cases[] = ['execute', $db, fn($db) => $statement->execute([2])];
    $db = $open();
    $db->beginTransaction();
    $cases[] = ['commit', $db, fn($db) => $db->commit()];
}
usleep(2_500_000);
foreach ($cases as [$name, $db, $use]) {
    echo "== $name\n";
    for ($i = 0; $i < 2; $i++) {
        try {
            // PHP also warns here when it finds the connection closed.
            $result = @$use($db);
            echo is_object($result) ? get_class($result) : var_export($result, true), "\n";
        } catch (PDOException $e) {
            echo json_encode($e->getCode()), ' ', $e->getMessage(), ' ', json_encode($e->errorInfo), "\n";
        }
        echo json_encode($db->errorInfo()), "\n";
    }
}
