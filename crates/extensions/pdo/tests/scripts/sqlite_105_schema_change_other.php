<?php
require __DIR__ . '/sqlite_helpers.inc';
$a = db();
fill($a, 3);
$b = db();
t(fn() => $b->query('SELECT * FROM t')->fetch(PDO::FETCH_ASSOC));
$s = $b->prepare('SELECT * FROM t');
$a->exec('ALTER TABLE t ADD COLUMN c DEFAULT 7');
$s->execute();
t(fn() => $s->fetch(PDO::FETCH_ASSOC));
t(fn() => $b->query('SELECT * FROM t')->fetch(PDO::FETCH_ASSOC));
$s = null;
$a->exec('DROP TABLE t');
t(fn() => $b->prepare('SELECT * FROM t'));
t(fn() => $b->query('SELECT * FROM t'));
t(fn() => $b->prepare('SELECT * FROM t'));
$a->exec('CREATE TABLE u(x)');
t(fn() => $b->query('SELECT * FROM u')->fetch());
t(fn() => $b->query('SELECT count(*) FROM u')->fetch());
