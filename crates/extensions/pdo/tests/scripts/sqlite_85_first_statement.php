<?php
// query() and prepare() run the first statement and ignore what follows it.
$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE t(x)');
foreach (['SELECT 1; INSERT INTO t VALUES (1)', 'INSERT INTO t VALUES (2); INSERT INTO t VALUES (3)',
    'SELECT 1; not sql', '; ; SELECT 5; SELECT 6', "SELECT 'a;b'; SELECT 2", 'SELECT 1; -- end',
    'SELECT ?1; SELECT :other', 'not sql; SELECT 1'] as $sql) {
    echo $sql, "\n";
    foreach (['query', 'prepare'] as $method) {
        try {
            $statement = $db->$method($sql);
            if ($method === 'prepare') $statement->execute();
            var_dump($statement->queryString, $statement->fetchAll(PDO::FETCH_NUM));
        } catch (PDOException $e) {
            echo $e->getMessage(), "\n";
        }
    }
    echo json_encode($db->query('SELECT x FROM t')->fetchAll(PDO::FETCH_COLUMN)), "\n";
}
// exec() runs them all.
var_dump($db->exec('INSERT INTO t VALUES (4); INSERT INTO t VALUES (5)'));
echo json_encode($db->query('SELECT x FROM t')->fetchAll(PDO::FETCH_COLUMN)), "\n";
