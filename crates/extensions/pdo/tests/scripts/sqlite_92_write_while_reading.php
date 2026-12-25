<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 30);
foreach($p->query('SELECT id,b FROM t') as $r) {
    $p->exec("UPDATE t SET b=b+100 WHERE id={$r['id']}");
    if($r['id']%10 == 0) {
        $p->exec("INSERT INTO t(a,b) VALUES('x',0)");
    }
    if($r['id'] > 60)break;
    echo $r['id'], ':', $r['b'], ' ';
}
t(fn() => $p->query('SELECT count(*),sum(b) FROM t')->fetch(PDO::FETCH_NUM));
