<?php
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p);
$a = $p->query('SELECT id FROM t ORDER BY id');
$b = $p->query('SELECT id FROM t ORDER BY id DESC');
for($i = 0;$i < 60;$i++) echo $a->fetchColumn(), '-', $b->fetchColumn(), ' ';
echo count($a->fetchAll()), count($b->fetchAll());
