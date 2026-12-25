<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
$p->exec('CREATE VIRTUAL TABLE f USING fts5(a)');
$s = $p->prepare('INSERT INTO f VALUES(?)');
foreach(['hello world', 'bye world'] as $x)$s->execute([$x]);
t(fn() => $p->query("SELECT a FROM f WHERE f MATCH 'world' ORDER BY rank")->fetchAll(PDO::FETCH_COLUMN));
t(fn() => $p->query('SELECT value FROM json_each(\'[1,"a",null]\')')->fetchAll(PDO::FETCH_COLUMN));
t(fn() => $p->query('SELECT random() BETWEEN -9223372036854775808 AND 9223372036854775807')->fetchColumn());
t(fn() => $p->query("WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<50000) SELECT sum(x) FROM n")->fetchColumn());
