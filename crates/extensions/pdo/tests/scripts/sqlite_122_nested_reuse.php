<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 10);
$in = $p->prepare('SELECT b FROM t WHERE id=?');
foreach($p->query('SELECT id FROM t') as $r) {
    $in->execute([$r['id']]);
    echo $in->fetchColumn(), ' ';
}
$s = $p->prepare('SELECT id FROM t');
$s->execute();
foreach($s as $r) {
    if($r['id'] == 3) {
        $s->execute();
    }
    echo $r['id'], ' ';
    if(($c = ($c??0)+1) > 15)break;
}
$x = $p->prepare('SELECT id FROM t WHERE id<4');
$y = $p->prepare('SELECT id FROM t WHERE id<4');
$x->execute();
$y->execute();
echo $x->fetchColumn(), $y->fetchColumn(), $x->fetchColumn(), $y->fetchColumn();
