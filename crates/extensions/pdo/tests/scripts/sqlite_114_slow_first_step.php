<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 3000);
$s = $p->prepare('SELECT count(*) FROM t x, t y WHERE x.b+y.b=?');
foreach([10, 4000, 10] as $v) {
    $s->execute([$v]);
    t(fn() => $s->fetchColumn());
}
t(fn() => $p->query('SELECT a FROM t ORDER BY b*7919%3001 LIMIT 3')->fetchAll(PDO::FETCH_COLUMN));
