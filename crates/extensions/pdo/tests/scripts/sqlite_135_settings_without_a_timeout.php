<?php
// Inside a transaction and while a cursor is open, with and without a timeout.
$file = tempnam(getcwd(), 'phera');
foreach (['sqlite::memory:', "sqlite:$file"] as $dsn) foreach ([0, 1, 60] as $timeout) {
    $p = new PDO($dsn, null, null, [PDO::ATTR_TIMEOUT => $timeout]);
    $p->exec('CREATE TABLE IF NOT EXISTS t(a); INSERT INTO t VALUES (1), (2), (3)');
    foreach (['cache_size' => 77, 'foreign_keys' => 1, 'recursive_triggers' => 1, 'temp_store' => 2, 'synchronous' => 1, 'user_version' => 5, 'busy_timeout' => 9] as $name => $value) {
        $try = function (string $when) use ($p, $name, $value) {
            try { $p->exec("PRAGMA $name = $value"); echo $when, ' ', $name, ' ', $p->query("PRAGMA $name")->fetchColumn(), "\n"; } catch (PDOException $e) { echo $when, ' ', $name, ' ', $e->getMessage(), "\n"; }
            try { $p->prepare("PRAGMA $name = " . ($value - 1))->execute(); echo $when, ' ', $name, ' ', $p->query("PRAGMA $name")->fetchColumn(), "\n"; } catch (PDOException $e) { echo $when, ' ', $name, ' ', $e->getMessage(), "\n"; }
        };
        $p->beginTransaction(); $try('in a transaction'); $p->rollBack();
        $s = $p->query('SELECT a FROM t'); $s->fetch(); $try('with a cursor'); echo count($s->fetchAll()), "\n";
        $p->beginTransaction(); $s = $p->query('SELECT a FROM t'); $s->fetch(); $try('with both'); echo count($s->fetchAll()), "\n"; $p->commit();
        $try('after');
    }
    $p = null; $s = null;
}
unlink($file);
