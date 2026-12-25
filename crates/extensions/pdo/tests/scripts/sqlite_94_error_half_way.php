<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 20);
$p->exec("UPDATE t SET b='{bad' WHERE id=8");
$s = $p->prepare("SELECT id, json_extract(CASE WHEN id=8 THEN b ELSE '[1]' END,'$[0]') j FROM t");
$s->execute();
for($i = 0;$i < 12;$i++) t(fn() => $s->fetch(PDO::FETCH_ASSOC));
t(fn() => $s->errorInfo());
t(fn() => $p->errorInfo());
$s->execute();
t(fn() => $s->fetchAll(PDO::FETCH_NUM));
t(fn() => $s->fetch());
$s->execute();
t(fn() => $s->fetchColumn());
