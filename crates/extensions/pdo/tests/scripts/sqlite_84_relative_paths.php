<?php
// A relative name follows chdir().
mkdir($argv[1] . '/sub dir%');
$db = new PDO('sqlite:app.db');
$db->exec("CREATE TABLE t(place); INSERT INTO t VALUES ('top')");
chdir($argv[1] . '/sub dir%');
$names = ['app.db', './app.db', '../app.db', 'file:uri.db', 'file:uri.db?mode=ro', 'file:../app.db',
    'file:missing.db?mode=ro', 'FILE:upper.db', "file:$argv[1]/app.db", "$argv[1]/app.db",
    '', ':memory:', 'file::memory:', 'file:name?mode=memory', 'missing/app.db'];
foreach ($names as $name) {
    try {
        $db = new PDO("sqlite:$name");
        $file = $db->query('PRAGMA database_list')->fetchColumn(2);
        $tables = $db->query('SELECT count(*) FROM sqlite_master')->fetchColumn();
        echo str_replace($argv[1], '', "$name: $file $tables\n");
    } catch (PDOException $e) {
        echo $name, ': ', $e->getMessage(), "\n";
    }
}
print_r(array_diff(scandir('.'), ['.', '..']));
