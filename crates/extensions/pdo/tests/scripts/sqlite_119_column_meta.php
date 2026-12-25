<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 3);
$s = $p->prepare('SELECT id,a,b,1.5 f,NULL n,x\'41\' x FROM t');
t(fn() => $s->getColumnMeta(0));
$s->execute();
for($i = 0;$i < 6;$i++) t(fn() => $s->getColumnMeta($i));
$s->fetch();
t(fn() => $s->getColumnMeta(2));
$s->fetchAll();
t(fn() => $s->getColumnMeta(2));
t(fn() => $s->getColumnMeta(9));
$s->closeCursor();
t(fn() => $s->getColumnMeta(0));
$e = $p->query('SELECT id FROM t WHERE 0');
t(fn() => $e->getColumnMeta(0));
t(fn() => $e->columnCount());
