<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
t(fn() => $p->query('SELECT abs(-9223372036854775808)'));
$s = $p->prepare('SELECT abs(?)');
t(fn() => $s->execute([5]));
t(fn() => $s->fetchAll());
$s->bindValue(1, PHP_INT_MIN, PDO::PARAM_INT);
t(fn() => $s->execute());
t(fn() => $s->errorCode());
t(fn() => $s->execute([7]));
t(fn() => $s->fetchColumn());
