<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 10);
$s = $p->query('SELECT * FROM t');
$s->fetch();
t(fn() => $p->exec('DROP TABLE t'));
t(fn() => $p->exec('VACUUM'));
t(fn() => $s->fetchColumn());
$s = null;
t(fn() => $p->exec('DROP TABLE t'));
t(fn() => $p->exec('VACUUM'));
