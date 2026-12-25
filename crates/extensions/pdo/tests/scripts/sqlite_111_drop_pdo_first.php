<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 10);
$s = $p->query('SELECT id FROM t');
$s->fetch();
$p = null;
t(fn() => $s->fetchColumn());
t(fn() => count($s->fetchAll()));
t(fn() => $s->execute());
t(fn() => $s->fetchColumn());
$s = null;
$p = db();
t(fn() => $p->exec('DROP TABLE t'));
