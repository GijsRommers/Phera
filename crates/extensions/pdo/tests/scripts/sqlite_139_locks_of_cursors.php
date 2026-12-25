<?php
// An open cursor of one statement keeps no lock for another one, and
// changes no setting's answer.
require __DIR__ . '/sqlite_helpers.inc';
$o = [PDO::ATTR_TIMEOUT => 0];
foreach (['DELETE', 'WAL'] as $mode) {
    foreach (['SELECT id FROM t', 'SELECT id FROM t WHERE b > 20', 'SELECT id FROM t WHERE id = 5'] as $sql) {
        foreach (['SELECT 1 UNION SELECT 2', 'SELECT a FROM temp.own', $sql] as $second) {
            $file = $argv[1] . '/' . md5("$mode$sql$second");
            $a = db($o, $file);
            $a->exec("PRAGMA journal_mode = $mode");
            fill($a, 40);
            $a->exec('CREATE TEMP TABLE own(a); INSERT INTO own VALUES (8), (9)');
            $b = db($o, $file);
            echo "$mode $sql, $second\n";
            $s = $a->query($sql);
            $s->fetch();
            $s->fetch();
            t(fn() => $a->inTransaction());
            $r = $a->query($second);
            $r->fetch();
            $s = null;
            t(fn() => $b->exec("INSERT INTO t(b) VALUES (30)"));
            t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
            $r->fetch();
            $r = null;
            t(fn() => $b->exec("INSERT INTO t(b) VALUES (30)"));
            t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());

            $s = $a->query($sql);
            $s->fetch();
            t(fn() => $a->exec('PRAGMA temp_store = 2'));
            t(fn() => $a->query('PRAGMA temp_store')->fetchColumn());
            $s->fetch();
            t(fn() => $a->exec('PRAGMA synchronous = 1'));
            t(fn() => $a->query('PRAGMA synchronous')->fetchColumn());
            t(fn() => $a->exec('BEGIN'));
            t(fn() => count($s->fetchAll()));
            t(fn() => $b->exec("INSERT INTO t(b) VALUES (30)"));
            t(fn() => $a->exec('COMMIT'));
            t(fn() => $b->exec("INSERT INTO t(b) VALUES (30)"));
            t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
        }
    }
    $file = "$argv[1]/$mode-temp-store";
    $a = db($o, $file);
    $a->exec("PRAGMA journal_mode = $mode");
    fill($a, 40);
    $s = $a->query('SELECT id FROM t WHERE b > 3');
    $s->fetch();
    $s->fetch();
    t(fn() => $a->exec('PRAGMA temp_store = 2'));
    t(fn() => $a->query('PRAGMA temp_store')->fetchColumn());
    t(fn() => count($s->fetchAll()));
}
