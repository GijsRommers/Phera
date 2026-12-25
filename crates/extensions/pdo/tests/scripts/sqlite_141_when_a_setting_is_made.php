<?php
// SQLite makes a setting when it compiles the statement, and again when it
// runs a statement that has expired since.
// Not after VACUUM: whether that expires statements depends on the version.
require __DIR__ . '/sqlite_helpers.inc';
$between = [
    'nothing' => fn($p) => null,
    'ANALYZE' => fn($p) => $p->exec('ANALYZE'),
    'ATTACH' => fn($p) => $p->exec("ATTACH ':memory:' AS other"),
    'CREATE TABLE' => fn($p) => $p->exec('CREATE TABLE one(a)'),
    'CREATE INDEX' => fn($p) => $p->exec('CREATE INDEX one ON t(a)'),
    'CREATE TEMP TABLE' => fn($p) => $p->exec('CREATE TEMP TABLE one(a)'),
    'a flag' => fn($p) => $p->exec('PRAGMA automatic_index = 0'),
    'the same flag' => fn($p) => $p->exec('PRAGMA recursive_triggers = 0'),
    'foreign_keys' => fn($p) => $p->exec('PRAGMA foreign_keys = 1'),
    'a text' => fn($p) => $p->query("SELECT 'foreign_keys', 'recursive_triggers'")->fetchAll(),
    'a comment' => fn($p) => $p->exec('INSERT INTO t VALUES (3) /* PRAGMA foreign_keys = 1 */'),
    'a new table' => fn($p) => $p->exec('CREATE TABLE foreign_keys(a)'),
    'a write' => fn($p) => $p->exec('DELETE FROM t WHERE a = 1'),
    'a long query' => fn($p) => $p->query('WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 90000) SELECT max(x) FROM n')->fetchAll(),
    'a rollback' => fn($p) => $p->exec('BEGIN; CREATE TABLE two(a); ROLLBACK'),
    'an error' => fn($p) => t(fn() => $p->query('SELECT * FROM nothing')),
    'user_version' => fn($p) => $p->query('PRAGMA user_version = 5')->fetchAll(),
    'the setting' => fn($p) => $p->query('PRAGMA cache_size')->fetchAll(),
];
foreach ([
    'cache_size' => [77, 88],
    'main.cache_size' => [77, 88],
    'synchronous' => [1, 0],
    'foreign_keys' => [1, 0],
    'recursive_triggers' => [1, 0],
    'automatic_index' => [0, 1],
    'temp_store' => [1, 2],
    'busy_timeout' => [7000, 8000],
    'journal_size_limit' => [700, 800],
    'mmap_size' => [65536, 131072],
] as $name => [$first, $second]) {
    foreach ($between as $what => $do) {
        $p = db([], $argv[1] . '/' . md5("$name$what"));
        $p->exec('CREATE TABLE t(a); INSERT INTO t VALUES (1), (2)');
        $now = fn() => $p->query("PRAGMA $name")->fetchColumn();
        echo "$name, $what: ";
        $read = $p->prepare("PRAGMA $name");
        $s = $p->prepare("PRAGMA $name = $first");
        echo $now(), ' ';
        $p->exec("PRAGMA $name = $second");
        $do($p);
        echo json_encode([$s->execute(), $s->fetchAll(PDO::FETCH_NUM)]), ' ', $now(), ' ';
        $read->execute();
        echo json_encode($read->fetchAll(PDO::FETCH_NUM)), ' ';
        $p->exec("PRAGMA $name = $second");
        $s->execute();
        echo $now(), ' ';
        $s->execute();
        $read->execute();
        echo json_encode($read->fetchAll(PDO::FETCH_NUM)), ' ';
        $s = $read = null;
        echo $now(), "\n";
    }
}
$p = db();
$p->exec('CREATE TABLE u(id INTEGER PRIMARY KEY); CREATE TABLE r(u REFERENCES u(id))');
$insert = $p->prepare('INSERT INTO r VALUES (?)');
t(fn() => $insert->execute([1]));
$on = $p->prepare('PRAGMA foreign_keys = 1');
t(fn() => $p->exec('INSERT INTO r VALUES (2)'));
t(fn() => $on->execute());
t(fn() => $insert->execute([3]));
$p->exec('PRAGMA foreign_keys = 0');
t(fn() => $insert->execute([4]));
t(fn() => $on->execute());
t(fn() => $insert->execute([5]));
