<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 30);
$s = $p->prepare('SELECT * FROM t WHERE id>? ');
$u = $p->prepare('DELETE FROM t WHERE id=?');
$s->execute([5]);
while($r = $s->fetch(PDO::FETCH_NUM)) {
    echo implode(',', $r), ' ';
    $u->execute([$r[0]+1]);
    echo $u->rowCount(), ' ';
}
t(fn() => $p->query('SELECT group_concat(id) FROM t')->fetchColumn());
