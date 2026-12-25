<?php
require __DIR__ . '/sqlite_helpers.inc';
foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING, PDO::ERRMODE_EXCEPTION] as $mode) {
    $p = db();
    $p->exec("DROP TABLE IF EXISTS t");
    fill($p, 3);
    $p->setAttribute(PDO::ATTR_ERRMODE, $mode);
    $s = $p->query("SELECT id, 1 a, 2 b FROM t");
    t(fn() => $s->fetchAll(PDO::FETCH_KEY_PAIR));
    t(fn() => $s->errorInfo());
    t(fn() => $p->errorInfo());
    t(fn() => $s->fetch(PDO::FETCH_NUM));
    $s = $p->query("SELECT id FROM t");
    t(fn() => $s->fetchAll(PDO::FETCH_KEY_PAIR));
    t(fn() => $s->fetchAll(PDO::FETCH_COLUMN, 5));
    t(fn() => $s->fetchAll(PDO::FETCH_COLUMN));
    $s = $p->query("SELECT id, 7 a FROM t");
    t(fn() => $s->fetch(PDO::FETCH_KEY_PAIR));
    $q = $p->query("SELECT 1,2,3");
    t(fn() => $q->fetch(PDO::FETCH_KEY_PAIR));
    $q->setFetchMode(PDO::FETCH_KEY_PAIR);
    $q->execute();
    t(fn() => $q->fetch());
    $q = $p->query("SELECT 1 WHERE 0");
    t(fn() => $q->fetchAll(PDO::FETCH_KEY_PAIR));
    t(fn() => $s->fetchAll(PDO::FETCH_COLUMN, 1));
    t(fn() => $s->fetchAll(PDO::FETCH_COLUMN, 1));
}
