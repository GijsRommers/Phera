<?php
// A statement that did not run yet shows the last error of its connection.
$db = new PDO('sqlite::memory:', null, null, [PDO::ATTR_ERRMODE => 0]);
$i = fn ($what, $s) => print("$what: " . json_encode([$s->errorCode(), $s->errorInfo()]) . "\n");
$i('fresh', $db->prepare('SELECT 1'));
$db->exec('nonsense'); $i('after failed exec', $db->prepare('SELECT 1'));
$db->exec('CREATE TABLE t (a UNIQUE)'); $i('after good exec', $db->prepare('SELECT 1'));
$s = $db->prepare('INSERT INTO t VALUES (1)'); $s->execute(); $s->execute(); $i('failed', $s); $i('next', $n = $db->prepare('SELECT 2'));
$n->execute(); $i('ran', $n); $i('next', $db->prepare('SELECT 3'));
$n = $db->prepare('SELECT 2 WHERE'); var_dump($n, $db->errorInfo()); $i('after failed prepare', $db->prepare('SELECT 3'));
$q = $db->query('SELECT 1'); $i('query', $q); $i('next', $db->prepare('SELECT 3'));
$q = $db->query('SELECT nope'); $q = $db->query('SELECT 1'); $i('query after error', $q); $i('next', $db->prepare('SELECT 3'));
$s->execute(); $x = $db->prepare('SELECT 4'); $db->beginTransaction(); $i('begun', $x); $i('next', $db->prepare('SELECT 3'));
var_dump($db->errorInfo());
$s->bindValue(3, 1); $s->execute(); $i('misuse', $s); $i('next', $db->prepare('SELECT 3'));
