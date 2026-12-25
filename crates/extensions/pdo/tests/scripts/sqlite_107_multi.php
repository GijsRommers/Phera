<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
t(fn() => $p->exec("CREATE TABLE t(a); INSERT INTO t VALUES(1),(2); INSERT INTO t VALUES(3)"));
t(fn() => $p->exec("INSERT INTO t VALUES(4); INSERT INTO nope VALUES(1); INSERT INTO t VALUES(5)"));
t(fn() => $p->query('SELECT count(*) FROM t; DELETE FROM t')->fetchColumn());
t(fn() => $p->query('SELECT count(*) FROM t')->fetchColumn());
t(fn() => $p->exec(''));
t(fn() => $p->exec(';'));
t(fn() => $p->exec('-- x'));
t(fn() => $p->exec('SELECT 1'));
t(fn() => $p->query('; SELECT 5')->fetchColumn());
t(fn() => $p->query("/* a;b */ SELECT ';' ; -- c")->fetchColumn());
t(fn() => $p->query('-- x'));
t(fn() => $p->prepare("SELECT 1\n\n")->execute());
t(fn() => $p->exec("\n  DELETE FROM t WHERE a=1\n "));
t(fn() => $p->prepare("  \n INSERT INTO t VALUES(9) ;  ")->execute());
t(fn() => $p->query('SELECT group_concat(a) FROM t')->fetchColumn());
