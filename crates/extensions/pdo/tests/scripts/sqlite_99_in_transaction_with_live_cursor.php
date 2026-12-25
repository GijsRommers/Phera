<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 20);
$s = $p->query('SELECT id FROM t');
for($i = 0;$i < 5;$i++)$s->fetch();
t(fn() => $p->inTransaction());
t(fn() => $p->exec('BEGIN'));
t(fn() => $p->inTransaction());
t(fn() => $s->fetchColumn());
t(fn() => $p->exec('ROLLBACK'));
t(fn() => $s->fetchColumn());
t(fn() => $p->exec('ROLLBACK'));
