<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 3);
t(fn() => $p->exec("ATTACH '$F.b' AS o"));
t(fn() => $p->exec('CREATE TABLE o.t(x)'));
t(fn() => $p->exec('INSERT INTO o.t VALUES(1),(2)'));
$p->beginTransaction();
$s = $p->prepare('INSERT INTO o.t VALUES(?)');
$s->execute([3]);
$p->commit();
t(fn() => $p->query('SELECT count(*) FROM o.t')->fetchColumn());
$s = $p->query('SELECT * FROM o.t');
$s->fetch();
t(fn() => $p->exec('DETACH o'));
$s = null;
t(fn() => $p->exec('DETACH o'));
t(fn() => $p->query('SELECT * FROM o.t'));
