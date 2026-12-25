<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
$p->exec("CREATE TABLE g(k,v,w); INSERT INTO g VALUES('a',1,NULL),('b',2,'x'),('a',3,''),(NULL,4,1.5),(5,x'41','z')");
$q = 'SELECT k,v,w FROM g';
foreach([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_BOTH, PDO::FETCH_OBJ, PDO::FETCH_NAMED, PDO::FETCH_COLUMN, PDO::FETCH_GROUP|PDO::FETCH_ASSOC, PDO::FETCH_UNIQUE|PDO::FETCH_NUM, PDO::FETCH_GROUP|PDO::FETCH_COLUMN, PDO::FETCH_KEY_PAIR] as $m) {
    t(fn() => $p->query($q)->fetchAll($m));
}
t(fn() => $p->query('SELECT k,v FROM g')->fetchAll(PDO::FETCH_KEY_PAIR));
t(fn() => $p->query($q)->fetchAll(PDO::FETCH_COLUMN, 2));
t(fn() => $p->query($q)->fetchAll(PDO::FETCH_COLUMN, 9));
t(fn() => $p->query('SELECT 1 AS a, 2 AS a, 3 AS "7"')->fetchAll(PDO::FETCH_NAMED));
t(fn() => $p->query('SELECT 1 AS a, 2 AS a, 3 AS "7"')->fetch());
$s = $p->query($q);
$s->fetch();
t(fn() => $s->fetchAll(PDO::FETCH_NUM));
t(fn() => $s->fetchAll());
t(fn() => $s->fetch());
t(fn() => $s->fetchColumn());
t(fn() => $s->fetchObject());
foreach([[PDO::ATTR_STRINGIFY_FETCHES => true], [PDO::ATTR_ORACLE_NULLS => PDO::NULL_EMPTY_STRING], [PDO::ATTR_ORACLE_NULLS => PDO::NULL_TO_STRING], [PDO::ATTR_CASE => PDO::CASE_UPPER]] as $o) {
    $z = db($o);
    t(fn() => $z->query($q)->fetchAll(PDO::FETCH_ASSOC));
    t(fn() => $z->query($q)->fetch(PDO::FETCH_ASSOC));
}
