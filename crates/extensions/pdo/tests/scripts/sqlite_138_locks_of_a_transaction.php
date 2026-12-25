<?php
// A statement that reads no table takes no lock, and no view of the file.
require __DIR__ . '/sqlite_helpers.inc';
$o = [PDO::ATTR_TIMEOUT => 0];
foreach (['DELETE', 'WAL'] as $mode) {
    foreach ([
        'SELECT 1',
        'SELECT abs(-5), max(1, 2)',
        'SELECT random() > 0 OR 1',
        'SELECT 1 UNION ALL SELECT 2',
        'SELECT count(*)',
        'SELECT count(*) FROM (SELECT 1 UNION SELECT 2)',
        'WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 5) SELECT x FROM n',
        "SELECT value FROM json_each('[4, 5]')",
        'SELECT a FROM temp.own',
        'SELECT count(*) FROM temp.own',
        'SELECT a FROM t',
        'SELECT count(*) FROM t',
        'SELECT a FROM v',
        'PRAGMA foreign_keys',
        'PRAGMA journal_mode',
        'INSERT INTO temp.own VALUES (3)',
        'INSERT INTO t VALUES (3)',
    ] as $number => $sql) {
        foreach ([false, true] as $keep) {
            $file = "$argv[1]/$mode-$number-" . (int) $keep;
            $a = db($o, $file);
            $a->exec("PRAGMA journal_mode = $mode");
            $a->exec('CREATE TABLE t(a); INSERT INTO t VALUES (1), (2); CREATE VIEW v AS SELECT a FROM t');
            $a->exec('CREATE TEMP TABLE own(a); INSERT INTO own VALUES (8), (9)');
            $b = db($o, $file);
            $a->beginTransaction();
            for ($round = 0; $round < 3; $round++) {
                echo "$mode $sql ", $keep ? 'open ' : '';
                $s = $a->query($sql);
                echo json_encode($s->fetchColumn()), ' ';
                if (!$keep) {
                    $s = null;
                }
                t(fn() => $b->exec('INSERT INTO t VALUES (10)'));
            }
            t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
            t(fn() => $a->exec('INSERT INTO t VALUES (11)'));
            $s = null;
            t(fn() => $a->rollBack());
            t(fn() => $b->exec('INSERT INTO t VALUES (12)'));
            t(fn() => $a->query('SELECT count(*) FROM t')->fetchColumn());
        }
    }
}
