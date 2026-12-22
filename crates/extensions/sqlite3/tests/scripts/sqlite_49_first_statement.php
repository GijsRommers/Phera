<?php
// prepare() takes the first statement; getSQL() leaves out the rest.
$db = new SQLite3(':memory:');
$db->enableExceptions(true);
$db->exec('CREATE TABLE t(x)');
foreach (['SELECT 1', 'SELECT 1; ', 'SELECT 1; not sql', 'SELECT :a, 2; SELECT :b', '; SELECT ?1; SELECT 3',
    "SELECT 'a;b', ?1 /* c;d */ ; SELECT 2", "-- x;y\nSELECT 1; SELECT 2", 'SELECT "t;u" FROM (SELECT 1 "t;u"); SELECT 2',
    'INSERT INTO t VALUES (2); INSERT INTO t VALUES (3)',
    'CREATE TRIGGER g AFTER INSERT ON t BEGIN SELECT 1; SELECT 2; END; SELECT 3'] as $sql) {
    $statement = $db->prepare($sql);
    var_dump($statement->paramCount(), $statement->getSQL());
    if ($statement->paramCount()) $statement->bindValue(1, 'v;w');
    $result = $statement->execute();
    try {
        // Reading runs a statement without rows again.
        var_dump($result->fetchArray(SQLITE3_NUM));
        $result->reset();
    } catch (Exception $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    var_dump($statement->getSQL(), $statement->getSQL(true));
}
var_dump($db->querySingle('SELECT group_concat(x) FROM t'));
