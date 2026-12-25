<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
$p->exec('CREATE TABLE t(id INTEGER PRIMARY KEY, a TEXT, b); CREATE INDEX i ON t(a)');
$p->beginTransaction();
$s = $p->prepare('INSERT INTO t(a,b) VALUES(?,?)');
for($i = 0;$i < 20000;$i++) $s->execute([md5($i), str_repeat('x', $i%300)]);
t(fn() => $p->query('SELECT count(*),sum(length(b)) FROM t')->fetch(PDO::FETCH_NUM));
$u = $p->prepare('UPDATE t SET b=? WHERE a=?');
for($i = 0;$i < 3000;$i++) {
    $u->execute([$i, md5($i*3)]);
}
t(fn() => $u->rowCount());
$p->commit();
t(fn() => $p->query('SELECT count(*),sum(length(b)),min(a) FROM t')->fetch(PDO::FETCH_NUM));
t(fn() => $p->query('PRAGMA integrity_check')->fetchColumn());
$p->beginTransaction();
for($i = 0;$i < 15000;$i++) $s->execute([md5(-$i), str_repeat('y', 200)]);
$p->rollBack();
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
t(fn() => $p->query('PRAGMA integrity_check')->fetchColumn());
