<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 60000);
$p->beginTransaction();
$p->exec("UPDATE t SET b=-5 WHERE id=59000");
$s = $p->query('SELECT id,b FROM t WHERE id=1 OR b<0');
t(fn() => $s->fetch(PDO::FETCH_NUM));
t(fn() => $s->fetch(PDO::FETCH_NUM));
t(fn() => $s->fetch(PDO::FETCH_NUM));
t(fn() => $p->query('SELECT count(*) FROM t WHERE b%7=1')->fetchColumn());
t(fn() => $p->rollBack());
t(fn() => $p->query('SELECT b FROM t WHERE id=59000')->fetchColumn());
