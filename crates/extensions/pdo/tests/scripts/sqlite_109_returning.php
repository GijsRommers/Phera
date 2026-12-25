<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 5);
$s = $p->query("INSERT INTO t(a,b) VALUES('q',1),('r',2),('s',3) RETURNING id,a");
t(fn() => $s->fetch(PDO::FETCH_NUM));
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
t(fn() => $s->fetchAll(PDO::FETCH_NUM));
t(fn() => $s->rowCount());
$p->beginTransaction();
$s = $p->query('DELETE FROM t WHERE id>5 RETURNING id');
t(fn() => $s->fetch(PDO::FETCH_NUM));
t(fn() => $p->rollBack());
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
$w = $p->query("WITH q AS (SELECT 1 x) INSERT INTO t(a) SELECT x FROM q");
t(fn() => $w->rowCount());
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
