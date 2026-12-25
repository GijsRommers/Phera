<?php
// Two connections take turns. After each step every lock has to be as with
// PHP: what one can do shows what the other holds.
require __DIR__ . '/sqlite_helpers.inc';
$o = [PDO::ATTR_TIMEOUT => 0];
$queries = [
    'SELECT 1', 'SELECT 1 UNION ALL SELECT 2', 'SELECT id FROM t', 'SELECT id FROM t WHERE b > 7',
    'SELECT id FROM t WHERE id = 3', 'SELECT id FROM t ORDER BY b DESC', 'SELECT count(*) FROM t',
    'SELECT max(id), count(*) FROM t', 'SELECT id FROM v', 'SELECT a FROM temp.own', 'SELECT a FROM u',
    'SELECT t.id FROM t JOIN u ON u.a < t.id', 'SELECT id, abs(id) FROM t', 'SELECT id, date(0) FROM t',
    'PRAGMA table_info(t)', 'PRAGMA foreign_keys', 'PRAGMA user_version', 'SELECT * FROM nothing',
    'SELECT changes()', 'SELECT id FROM t WHERE a LIKE \'n1%\'',
    // Its rows take too long for the worker.
    'SELECT id FROM t WHERE (WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 15000 + id) SELECT max(x) FROM n) > 0',
];
$writes = [
    "INSERT INTO t(a, b) VALUES ('new', 9)", 'UPDATE t SET b = b + 1 WHERE id = 4', 'UPDATE t SET b = b + 1',
    'DELETE FROM t WHERE id = 6', 'INSERT INTO own VALUES (1)', 'INSERT INTO u VALUES (5)',
    'INSERT INTO t SELECT NULL, a, b FROM t WHERE id < 3', 'INSERT INTO t(id) VALUES (1)',
    'PRAGMA foreign_keys = 1', 'PRAGMA cache_size = 90', 'PRAGMA temp_store = 2', 'PRAGMA user_version = 3',
    'CREATE TABLE IF NOT EXISTS more(a)', 'DROP TABLE IF EXISTS more', 'BEGIN', 'BEGIN IMMEDIATE', 'COMMIT', 'ROLLBACK',
    'SAVEPOINT s', 'RELEASE s', 'ROLLBACK TO s', 'ANALYZE',
];
for ($seed = 1; $seed <= 60; $seed++) {
    mt_srand($seed);
    $file = "$argv[1]/random-$seed";
    $p = [db($o, $file), db($o, $file)];
    $p[0]->exec('PRAGMA journal_mode = ' . ($seed % 2 ? 'DELETE' : 'WAL'));
    fill($p[0], 12);
    $p[0]->exec('CREATE TABLE u(a); INSERT INTO u VALUES (1), (2); CREATE VIEW v AS SELECT id FROM t WHERE b > 4');
    foreach ($p as $each) {
        $each->exec('CREATE TEMP TABLE own(a); INSERT INTO own VALUES (8), (9), (10)');
    }
    $open = [[], []];
    for ($step = 0; $step < 60; $step++) {
        $who = mt_rand(0, 3) ? 0 : 1;
        $c = $p[$who];
        $slot = mt_rand(0, 2);
        $what = mt_rand(0, 9);
        $query = $queries[mt_rand(0, count($queries) - 1)];
        $write = $writes[mt_rand(0, count($writes) - 1)];
        echo "$seed.$step $who ";
        t(function () use ($c, $who, $slot, $what, $query, $write, &$open) {
            $s = $open[$who][$slot] ?? null;
            switch ($what) {
                case 0: case 1: case 2:
                    echo "$slot = $query ";
                    $open[$who][$slot] = null;
                    $open[$who][$slot] = $c->query($query);
                    return $open[$who][$slot]->fetch(PDO::FETCH_NUM);
                case 3: case 4:
                    echo "fetch $slot ";
                    return $s?->fetch(PDO::FETCH_NUM);
                case 5:
                    echo "all $slot ";
                    return $s?->fetchAll(PDO::FETCH_COLUMN);
                case 6:
                    echo "again $slot ";
                    return [$s?->execute(), $s?->fetchColumn()];
                case 7:
                    echo "close $slot ";
                    unset($open[$who][$slot]);
                    return null;
                default:
                    echo "$write ";
                    return $c->exec($write);
            }
        });
    }
    $open = $s = null;
    foreach ($p as $each) {
        t(fn() => $each->query('SELECT count(*), sum(b) FROM t')->fetch(PDO::FETCH_NUM));
    }
}
