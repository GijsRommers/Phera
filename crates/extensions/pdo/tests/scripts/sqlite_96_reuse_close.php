<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 10);
$s = $p->prepare('SELECT id FROM t WHERE id>:x');
foreach([1, 5, 9, 10] as $x) {
    $s->execute(['x' => $x]);
    t(fn() => $s->fetch(PDO::FETCH_NUM));
    if($x == 5) t(fn() => $s->closeCursor());
    t(fn() => $s->fetch(PDO::FETCH_NUM));
}
t(fn() => $s->execute());
t(fn() => $s->fetchAll(PDO::FETCH_COLUMN));
$s->bindValue(':x', 3);
t(fn() => $s->execute());
t(fn() => $s->fetchAll(PDO::FETCH_COLUMN));
