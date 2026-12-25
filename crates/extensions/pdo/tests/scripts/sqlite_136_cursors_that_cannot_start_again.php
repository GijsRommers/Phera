<?php
// A cursor goes on after a write, whatever its rows depend on.
function open($attach = false) {
    $p = new PDO('sqlite::memory:');
    $p->exec('CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT, at TEXT); CREATE TABLE log(x)');
    $p->exec("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 300) INSERT INTO t SELECT i, 'n' || i, '2020-01-01' FROM n");
    $p->exec('CREATE VIEW shuffled AS SELECT id FROM t ORDER BY random()');
    $p->exec('CREATE VIEW outer_view AS SELECT id FROM shuffled');
    $p->exec('CREATE VIEW third AS WITH w AS (SELECT id FROM outer_view) SELECT id FROM w');
    $p->exec('CREATE VIEW counted AS SELECT id, changes() c, total_changes() tc, last_insert_rowid() l FROM t');
    $p->exec('CREATE VIEW "ran" AS SELECT id, "random"() r, randomblob(4) b FROM t');
    $p->exec('CREATE TEMP TABLE private AS SELECT id FROM t');
    $p->exec('CREATE TEMP VIEW tv AS SELECT id FROM private ORDER BY random()');
    // An attached database can have views as well.
    if (!$attach) return $p;
    $p->exec("ATTACH ':memory:' AS other");
    $p->exec('CREATE TABLE other.o AS SELECT id FROM t');
    $p->exec('CREATE VIEW other.ov AS SELECT id FROM o ORDER BY random()');
    return $p;
}
$alone = open();
$both = open(true);
$writes = ['INSERT INTO log VALUES (1)', 'DELETE FROM log WHERE x = 1', 'CREATE TABLE IF NOT EXISTS later(a)', 'PRAGMA cache_size = 100', 'PRAGMA user_version = 4'];
foreach (['SELECT id FROM shuffled', 'SELECT id FROM outer_view', 'SELECT id FROM third', 'SELECT id FROM private ORDER BY random()', 'SELECT id FROM tv', 'SELECT id FROM other.o ORDER BY random()', 'SELECT id FROM other.ov',
    'SELECT id FROM t ORDER BY random()', 'SELECT id FROM t ORDER BY /**/ RANDOM ()', 'SELECT id FROM (SELECT id FROM shuffled LIMIT 300)', 'SELECT id FROM t ORDER BY (SELECT random() + t.id)',
    'SELECT id FROM t ORDER BY id DESC', 'SELECT name AS id FROM t ORDER BY name', 'SELECT DISTINCT id FROM shuffled', 'SELECT id FROM t WHERE id IN (SELECT id FROM shuffled)', 'SELECT id FROM t UNION SELECT id FROM shuffled',
    'SELECT value AS id FROM json_each((SELECT json_group_array(id) FROM t)) ORDER BY random()', 'SELECT rank AS id FROM (SELECT row_number() OVER (ORDER BY random()) AS rank FROM t)'] as $sql) {
    foreach (str_contains($sql, 'other') ? [$both] : [$alone, $both] as $p) foreach ($writes as $write) {
        $ids = [];
        foreach ($p->query($sql) as $n => $row) { $ids[] = $row['id']; if ($n == 10 || $n == 100) $p->exec($write); }
        $s = $p->prepare($sql); $s->execute(); $more = [];
        for ($n = 0; $row = $s->fetch(PDO::FETCH_NUM); $n++) { $more[] = $row[0]; if ($n == 0) $p->exec($write); }
        echo count($ids), ' ', count(array_unique($ids)), ' ', count($more), ' ', count(array_unique($more)), ' ';
    }
    echo $sql, "\n";
}
// The rows that PHP sees are those of one execution.
foreach (['SELECT id, c, tc, l FROM counted', 'SELECT id, r r1, r c, 1 tc, 1 l FROM ran WHERE r IS NULL', 'SELECT changes() c, total_changes() tc, last_insert_rowid() l FROM t'] as $sql) {
    $p = open();
    $p->exec('INSERT INTO log VALUES (1), (2), (3)');
    $seen = [];
    foreach ($p->query($sql) as $n => $row) { $seen["$row[c] $row[tc] $row[l]"] = $n; if ($n == 100) $p->exec('INSERT INTO log VALUES (5), (6)'); }
    echo json_encode($seen), "\n";
}
// What the last statement changed is still known to the next one.
$p = open();
$p->exec('CREATE VIEW last AS SELECT changes() c');
$p->exec('CREATE TABLE d(a, c DEFAULT (0)); CREATE TABLE seen(c); CREATE TRIGGER g AFTER INSERT ON d BEGIN INSERT INTO seen SELECT changes(); END');
$p->beginTransaction();
$p->exec("UPDATE t SET name = 'x' WHERE id < 6"); $p->exec('INSERT INTO log SELECT c FROM last');
$p->exec("UPDATE t SET name = 'x' WHERE id < 7"); $p->exec('INSERT INTO log VALUES (changes())');
$p->exec("UPDATE t SET name = 'x' WHERE id < 8"); $p->exec('INSERT INTO log VALUES ((SELECT c FROM last))');
$p->exec("UPDATE t SET name = 'x' WHERE id < 9"); $p->exec('INSERT INTO d(a) VALUES (1)');
$p->exec("UPDATE t SET name = 'x' WHERE id < 10"); echo $p->query('SELECT name FROM t WHERE id = 1')->fetchColumn(), $p->query('SELECT id FROM t')->fetchColumn(), $p->query('SELECT changes()')->fetchColumn(), $p->query('SELECT c FROM last')->fetchColumn(), "\n";
$p->commit();
echo json_encode($p->query('SELECT x FROM log')->fetchAll(PDO::FETCH_COLUMN)), json_encode($p->query('SELECT c FROM seen')->fetchAll(PDO::FETCH_COLUMN)), "\n";
$s = $p->prepare("SELECT date('now') = date('now', 'localtime') OR 1, strftime('%Y', at) FROM t"); $s->execute(); $n = 0;
while ($row = $s->fetch(PDO::FETCH_NUM)) { if ($n++ % 100 == 0) { $p->exec('INSERT INTO log VALUES (1)'); echo json_encode($row); } }
echo $n, "\n";
foreach (['SELECT random() IS NULL', "SELECT datetime('now') > '2020'", 'VALUES (random() IS NULL), (2), (3)', 'SELECT 1 UNION ALL SELECT random() IS NULL'] as $sql) { $s = $p->query($sql); while (($c = $s->fetchColumn()) !== false) { echo $c, ' '; $p->exec('INSERT INTO log VALUES (1)'); } echo "\n"; }
// At most one row: it is the same cursor after a write, and holds its lock until the end.
$p = open();
foreach (['SELECT id, random() IS NULL FROM t WHERE id = 5', "SELECT id, date('now') > '2020' FROM t WHERE id = 6 AND at < datetime('now')", 'SELECT id, changes() FROM t WHERE id = 7', 'SELECT id, random() IS NULL FROM t WHERE id IN (8, 9)', 'SELECT id, random() IS NULL FROM t LIMIT 1'] as $sql) {
    $s = $p->query($sql);
    try { $p->exec('INSERT INTO log VALUES (1), (2)'); $p->exec('DROP TABLE log'); echo "dropped\n"; } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
    echo json_encode($s->fetchAll(PDO::FETCH_NUM)), "\n";
    $p->exec('DROP TABLE log'); $p->exec('CREATE TABLE log(x)');
}
