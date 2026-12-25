<?php
// The files of a write-ahead log are there from the first statement that
// reads the file until the last connection closes.
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
$p->exec('PRAGMA journal_mode=WAL');
fill($p, 3);
$p = null;
function files($label)
{
    global $F;
    clearstatcache();
    echo $label, ': ', json_encode([file_exists("$F-wal"), file_exists("$F-shm")]), "\n";
}
// The last connection may close a moment later than in PHP.
for ($i = 0; $i < 200 && file_exists("$F-wal"); $i++) {
    usleep(5000);
    clearstatcache();
}
files('closed');
$p = db();
files('new PDO');
$p->setAttribute(PDO::ATTR_TIMEOUT, 3);
t(fn() => $p->exec('PRAGMA foreign_keys=ON'));
files('foreign_keys');
t(fn() => $p->beginTransaction());
files('begin');
t(fn() => $p->commit());
t(fn() => $p->lastInsertId());
files('commit');
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
files('select');
t(fn() => $p->query('PRAGMA foreign_keys')->fetchColumn());
$p = null;
for ($i = 0; $i < 200 && file_exists("$F-wal"); $i++) {
    usleep(5000);
    clearstatcache();
}
files('closed');
foreach (['BEGIN IMMEDIATE', 'PRAGMA synchronous=1', 'SELECT 1', 'SELECT * FROM nothing', 'PRAGMA user_version'] as $first) {
    $p = db([PDO::ATTR_ERRMODE => PDO::ERRMODE_SILENT]);
    t(fn() => $p->exec($first));
    t(fn() => $p->query('SELECT a FROM t WHERE id=2')->fetchColumn());
    files($first);
    $p = null;
    for ($i = 0; $i < 200 && file_exists("$F-wal"); $i++) {
        usleep(5000);
        clearstatcache();
    }
}
$a = db();
$b = db();
t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
t(fn() => $b->exec('INSERT INTO t(a) VALUES(1)'));
t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
