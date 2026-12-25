<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = new PDO('sqlite::memory:');
fill($p, 2000);
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
foreach($p->query('SELECT id FROM t WHERE id<50') as $r) $p->exec('DELETE FROM t WHERE id='.($r['id']+1));
t(fn() => $p->query('SELECT count(*),min(id),max(id) FROM t')->fetch(PDO::FETCH_NUM));
t(fn() => $p->exec('UPDATE t SET b=b+1'));
$p->beginTransaction();
t(fn() => $p->exec('DELETE FROM t'));
$p->rollBack();
t(fn() => $p->query('SELECT sum(b) FROM t')->fetchColumn());
$q = new PDO('sqlite::memory:');
t(fn() => $q->query('SELECT * FROM t'));
$e = new PDO('sqlite:');
t(fn() => $e->exec('CREATE TABLE a(b); INSERT INTO a VALUES(1)'));
t(fn() => $e->query('SELECT * FROM a')->fetchAll());
