<?php
require __DIR__ . '/../support.php';
$r->setOption(Redis::OPT_PREFIX, $p);
foreach (['pipeline', 'multi'] as $mode) {
    $r->hSet('hash', "field\0", "value\0");
    $r->rPush('queue', 'left', 'middle', 'right');
    $r->$mode();
    $r->hGet('hash', "field\0");
    $r->hGet('hash', 'missing');
    $r->lPop('queue');
    $r->rPop('queue');
    $r->lPop('queue', 2);
    $r->lPop('queue');
    check(fn() => $r->exec());
}
finish();
