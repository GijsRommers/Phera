<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
$p->exec('CREATE TABLE v(a,b,c,d,e)');
$s = $p->prepare('INSERT INTO v VALUES(?,?,?,?,?)');
$s->bindValue(1, PHP_INT_MAX, PDO::PARAM_INT);
$s->bindValue(2, null);
$s->bindValue(3, "\xff\xfe\0x");
$s->bindValue(4, "a\0b", PDO::PARAM_LOB);
$s->bindValue(5, true, PDO::PARAM_BOOL);
$s->execute();
$s->execute([PHP_INT_MIN, 1.5, NAN, INF, '']);
$s->execute([1e100, -0.0, 'é', false, 0.1+0.2]);
foreach($p->query('SELECT *,typeof(a),typeof(b),typeof(c),typeof(d),typeof(e) FROM v', PDO::FETCH_NUM) as $r) {
    foreach($r as $x) var_dump(is_string($x) ? bin2hex($x):$x);
}
var_dump($p->query('SELECT 9223372036854775807, -9223372036854775808, 9223372036854775808, 1e999, x\'00ff\'')->fetch(PDO::FETCH_NUM) === [PHP_INT_MAX, PHP_INT_MIN, 9.2233720368547758E+18, INF, "\0\xff"]);
