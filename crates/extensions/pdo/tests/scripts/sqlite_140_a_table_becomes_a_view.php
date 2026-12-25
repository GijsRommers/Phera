<?php
// Another connection puts a view with random rows in the place of a table.
require __DIR__ . '/sqlite_helpers.inc';
$o = [PDO::ATTR_TIMEOUT => 0];
foreach ([
    'nothing' => fn($a) => null,
    'a setting' => fn($a) => $a->exec('PRAGMA foreign_keys = 1'),
    'a pragma' => fn($a) => $a->exec('PRAGMA user_version = 4'),
    'a table' => fn($a) => $a->exec('CREATE TABLE another(a)'),
    'a temporary table' => fn($a) => $a->exec('CREATE TEMP TABLE another(a)'),
    'a transaction' => fn($a) => $a->exec('BEGIN; CREATE TABLE another(a); ROLLBACK'),
    'an error' => fn($a) => t(fn() => $a->query('SELECT * FROM nothing')),
] as $name => $change) {
    foreach (['DELETE', 'WAL'] as $mode) {
        foreach (['SELECT id FROM t', 'SELECT id FROM t WHERE id > ?', 'SELECT id FROM t WHERE id <> 0'] as $sql) {
            $file = $argv[1] . '/' . md5("$name$mode$sql");
            $a = db($o, $file);
            $a->exec("PRAGMA journal_mode = $mode");
            fill($a, 300);
            $a->exec('CREATE TABLE log(a)');
            $s = $a->prepare($sql);
            $change($a);
            $values = str_contains($sql, '?') ? [0] : [];
            for ($i = 0; $i < 3; $i++) {
                $s->execute($values);
                $s->fetch();
                $s->closeCursor();
                // The second time it changes what is known of the statement.
                if ($i === 1 && $name !== 'a table' && $name !== 'a temporary table') {
                    $change($a);
                    break;
                }
            }
            t(fn() => $a->query('SELECT count(*) FROM log WHERE a > 0')->fetchColumn());
            t(fn() => $a->query('SELECT id FROM t')->fetch(PDO::FETCH_NUM));
            $b = db($o, $file);
            $b->exec('ALTER TABLE t RENAME TO old; CREATE VIEW t AS SELECT * FROM old ORDER BY random()');
            $s->execute($values);
            $seen = [];
            while (($id = $s->fetchColumn()) !== false) {
                $seen[] = $id;
                if (count($seen) % 50 === 0) {
                    try {
                        $a->exec('INSERT INTO log VALUES (1)');
                    } catch (PDOException $e) {
                        echo $e->getMessage(), "\n";
                    }
                }
            }
            echo "$name $mode $sql: ", count($seen), ' rows, ', count(array_unique($seen)), " different\n";
            t(fn() => $a->query('SELECT count(*) FROM log')->fetchColumn());
        }
    }
}
