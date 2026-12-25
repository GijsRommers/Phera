<?php
// Large enough to be read in parts, on a file and in memory.
$file = tempnam(getcwd(), 'phera');
foreach (['sqlite::memory:', "sqlite:$file"] as $dsn) {
    $p = new PDO($dsn);
    $p->exec('CREATE TABLE t(id INTEGER PRIMARY KEY); CREATE TABLE log(x)');
    $p->exec('WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 300) INSERT INTO t SELECT i FROM n');
    $views = fn() => $p->query("SELECT count(*) FROM sqlite_schema WHERE type = 'view'")->fetchColumn();
    $count = function (string $sql, ?string $write) use ($p) {
        $ids = [];
        foreach ($p->query($sql) as $n => $row) { $ids[] = $row['id']; if ($n == 100 && $write) $p->exec($write); }
        echo count($ids), ' ', count(array_unique($ids)), ' ', $sql, "\n";
    };
    // The same text before and after there is a view with that name.
    foreach (['CREATE TABLE v(id); INSERT INTO v SELECT id FROM t', 'DROP TABLE v; CREATE VIEW v AS SELECT id FROM t ORDER BY random()', 'DROP VIEW v; CREATE VIEW v AS SELECT id FROM t', 'DROP VIEW v; CREATE TEMP VIEW v AS SELECT id FROM main.t ORDER BY random()'] as $change) {
        $p->exec($change);
        echo $views(), ' ';
        foreach ([1, 2, 3] as $round) $count('SELECT id FROM v', 'INSERT INTO log VALUES (1)');
        $count('SELECT id FROM v', 'BEGIN');
        $count('SELECT id FROM v', 'COMMIT');
        $count('SELECT id FROM v', "ATTACH ':memory:' AS more");
        $p->exec('DETACH more');
        $count('SELECT id FROM v', null);
    }
    // Two cursors on it at once, and one that is left open.
    $a = $p->query('SELECT id FROM v'); $b = $p->query('SELECT id FROM v'); $open = $p->query('SELECT id FROM v'); $open->fetch();
    $x = $y = [];
    for ($n = 0; $n < 300; $n++) { $x[] = $a->fetchColumn(); $y[] = $b->fetchColumn(); if ($n % 50 == 7) $p->exec('INSERT INTO log VALUES (2)'); }
    echo count(array_unique($x)), ' ', count(array_unique($y)), ' ', count($open->fetchAll()), ' ', $x == $y ? 'same' : 'different', "\n";
    // One row without a table stays a cursor: SQLite counts it as busy.
    foreach (['SELECT random() IS NULL', "SELECT datetime('now') > '2020'", 'SELECT 1'] as $sql) {
        $s = $p->query($sql);
        foreach (['VACUUM', 'INSERT INTO log VALUES (3)', 'DROP TABLE IF EXISTS nothing', 'VACUUM'] as $busy) {
            try { $p->exec($busy); echo "ok\n"; } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
            if ($busy[0] == 'D') var_dump($s->fetchColumn(), $s->fetchColumn());
        }
        $s = null;
    }
    $p = $a = $b = $open = null;
}
unlink($file);
// Another connection puts a view in the place of a table.
$p = new PDO("sqlite:$file"); $other = new PDO("sqlite:$file");
$p->exec('CREATE TABLE t(id INTEGER PRIMARY KEY); CREATE TABLE v(id INTEGER); CREATE TABLE log(x)');
$p->exec('WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 300) INSERT INTO t SELECT i FROM n');
$p->exec('INSERT INTO v SELECT id FROM t');
$s = $p->prepare('SELECT id FROM v');
foreach (['SELECT 1', 'DROP TABLE v; CREATE VIEW v AS SELECT id FROM t ORDER BY random()', 'SELECT 1', 'DROP VIEW v; CREATE VIEW v AS SELECT id FROM t ORDER BY id DESC', 'DROP VIEW v; CREATE VIEW v AS SELECT id FROM t ORDER BY random()'] as $change) {
    $other->exec($change);
    $s->execute(); $ids = [];
    while (($id = $s->fetchColumn()) !== false) { $ids[] = $id; if (count($ids) == 100) $p->exec('INSERT INTO log VALUES (1)'); }
    echo count($ids), ' ', count(array_unique($ids)), "\n";
}
$p = $s = $other = null;
unlink($file);
