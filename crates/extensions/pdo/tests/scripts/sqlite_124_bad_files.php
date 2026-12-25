<?php
require __DIR__ . '/sqlite_helpers.inc';
file_put_contents($F, 'this is not a database, it is a text file of some length...........................................................');
t(fn() => db()->query('SELECT 1')->fetchColumn());
t(fn() => db()->query('SELECT * FROM t'));
t(fn() => db()->exec('CREATE TABLE a(b)'));
unlink($F);
t(fn() => db([PDO::SQLITE_ATTR_OPEN_FLAGS => PDO::SQLITE_OPEN_READONLY]));
t(fn() => db([], '/nonexistent/dir/x.db'));
$p = db();
fill($p, 2);
$r = db([PDO::SQLITE_ATTR_OPEN_FLAGS => PDO::SQLITE_OPEN_READONLY]);
t(fn() => $r->query('SELECT count(*) FROM t')->fetchColumn());
t(fn() => $r->exec('DELETE FROM t'));
$r->beginTransaction();
t(fn() => $r->exec('INSERT INTO t(a) VALUES(1)'));
t(fn() => $r->rollBack());
