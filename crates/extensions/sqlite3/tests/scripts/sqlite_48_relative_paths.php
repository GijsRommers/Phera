<?php
// A relative name follows chdir(), and is never a URI.
mkdir($argv[1] . '/sub');
(new SQLite3('app.db'))->exec('CREATE TABLE t(x)');
chdir($argv[1] . '/sub');
foreach (['app.db', '../app.db', 'file:uri.db', "$argv[1]/app.db", '', ':memory:', 'missing/app.db'] as $name) {
    try {
        $db = new SQLite3($name);
        $file = $db->querySingle('PRAGMA database_list', true)['file'];
        echo str_replace($argv[1], '', "$name: $file "), $db->querySingle('SELECT count(*) FROM sqlite_master'), "\n";
    } catch (Exception $e) {
        echo get_class($e), ' ', $e->getCode(), ' ', $e->getMessage(), "\n";
    }
}
new SQLite3('file:flag.db', SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE | 0x40);
print_r(array_diff(scandir('.'), ['.', '..']));
