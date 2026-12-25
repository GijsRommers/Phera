<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 60000);
$s = $p->query('SELECT id FROM t WHERE id<3 OR (b%99991=0 AND length(a)>0) OR id=59999');
while(($r = $s->fetchColumn()) !== false) echo $r, ' ';
$s = $p->query('SELECT id FROM t WHERE id<3 OR id=59999 OR a LIKE \'%5999%\'');
echo $s->fetchColumn(), ' ';
$q = $p->query('SELECT id FROM t LIMIT 5');
$q->fetch();
echo $s->fetchColumn(), ' ', $q->fetchColumn(), ' ', implode(',', $s->fetchAll(PDO::FETCH_COLUMN)), ' ', implode(',', $q->fetchAll(PDO::FETCH_COLUMN));
t(fn() => $p->inTransaction());
t(fn() => $p->exec('DELETE FROM t WHERE id=1'));
