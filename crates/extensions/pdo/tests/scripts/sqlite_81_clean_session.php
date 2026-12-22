<?php
$dsn = 'sqlite:' . $argv[1] . '/sessions.db';
$p = new PDO($dsn);
$p->exec('CREATE TABLE t(x); INSERT INTO t VALUES (1), (2)');
unset($p);
foreach (['SELECT * FROM t', '; /* session */ PRAGMA reverse_unordered_selects=ON',
          " ; ATTACH ':memory:' AS extra", 'BEGIN IMMEDIATE', 'CREATE TEMP TABLE tmp(x)'] as $sql) {
    $p = new PDO($dsn);
    $p->query($sql);
    unset($p);
    usleep(10000);
    $p = new PDO($dsn);
    var_dump($p->inTransaction(), $p->lastInsertId(),
        $p->query('SELECT * FROM t')->fetchAll(PDO::FETCH_COLUMN),
        $p->query('SELECT name FROM pragma_database_list')->fetchAll(PDO::FETCH_COLUMN),
        $p->query('SELECT name FROM sqlite_temp_master')->fetchAll(PDO::FETCH_COLUMN));
    unset($p);
}
// Looking for temporary tables leaves no temporary database behind.
foreach (['SELECT name FROM sqlite_temp_master', 'SELECT * FROM t ORDER BY x'] as $sql) {
    for ($i = 0; $i < 2; $i++) {
        $p = new PDO($dsn);
        echo json_encode($p->query('SELECT name FROM pragma_database_list')->fetchAll(PDO::FETCH_COLUMN)), "\n";
        $p->query($sql)->fetchAll();
        unset($p);
        usleep(20000);
    }
}
