<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 200);
function g($p, $m) {
    foreach($p->query("SELECT id FROM t WHERE id%$m=0") as $r) yield $r['id'];
}
$a = g($p, 3);
$b = g($p, 5);
$o = [];
while($a->valid() || $b->valid()) {
    if($a->valid()) {
        $o[] = $a->current();
        $a->next();
    }
    if($b->valid()) {
        $o[] = -$b->current();
        $b->next();
    }
    if(count($o) == 20)$p->exec('INSERT INTO t(a) VALUES(1)');
}
echo implode(',', $o);
unset($a, $b);
t(fn() => $p->exec('DELETE FROM t'));
