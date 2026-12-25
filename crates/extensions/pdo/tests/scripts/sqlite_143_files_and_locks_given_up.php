<?php
// A connection or cursor that goes away gives up its file and its lock at once.
$dir = $argv[1];
$n = 8;
$slow = 'WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM n WHERE x < 150000) SELECT a FROM t WHERE (SELECT count(*) FROM n) > 0';
$open = fn($f, $t = 0) => new PDO("sqlite:$f", null, null, [PDO::ATTR_TIMEOUT => $t]);
$cases = [
    'wal reopen' => function ($f, $m) use ($open) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p = null;
        $q = $open($f);
        $q->prepare('SELECT a FROM t');
        return 'ok';
    },
    'copy' => function ($f, $m) use ($open) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2)");
        $p = null;
        $w = file_exists("$f-wal");
        copy($f, "$f.copy");
        return json_encode([$w, $open("$f.copy")->query('SELECT count(*) FROM t')->fetchColumn()]);
    },
    'closeCursor' => function ($f, $m) use ($open, $slow) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $s = $p->query($slow);
        $s->fetch();
        $s->closeCursor();
        $q = $open($f);
        $q->exec('VACUUM');
        $q->exec('INSERT INTO t VALUES (4)');
        return 'ok';
    },
    'statement null' => function ($f, $m) use ($open, $slow) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $s = $p->query($slow);
        $s->fetch();
        $s = null;
        $q = $open($f);
        $q->exec('VACUUM');
        return 'ok';
    },
    'both null' => function ($f, $m) use ($open, $slow) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $s = $p->query($slow);
        $s->fetch();
        $p = null;
        $s = null;
        $w = file_exists("$f-wal");
        $q = $open($f);
        $q->exec('PRAGMA locking_mode = exclusive');
        $q->exec('INSERT INTO t VALUES (4)');
        return json_encode($w);
    },
    'open transaction' => function ($f, $m) use ($open) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->beginTransaction();
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $p = null;
        $q = $open($f);
        $q->exec('INSERT INTO t VALUES (4)');
        return $q->query('SELECT count(*) FROM t')->fetchColumn();
    },
    'returning' => function ($f, $m) use ($open) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $q = $open($f);
        $r = [];
        foreach ([1, 2] as $i) { $id = $p->query("INSERT INTO t VALUES ($i), (5) RETURNING rowid")->fetchColumn(); $r[] = $q->query("SELECT count(*) FROM t")->fetchColumn(); $q->exec('INSERT INTO t VALUES (9)'); }
        return json_encode($r);
    },
    'returning, closeCursor' => function ($f, $m) use ($open) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $q = $open($f);
        $s = $p->query("INSERT INTO t VALUES (1), (5) RETURNING rowid");
        $s->fetch();
        $s->closeCursor();
        $q->exec('INSERT INTO t VALUES (9)');
        return $q->query("SELECT count(*) FROM t")->fetchColumn();
    },
    'execute again' => function ($f, $m) use ($open, $slow) {
        $p = $open($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $s = $p->prepare($slow);
        $s->execute();
        $s->fetch();
        $s->execute();
        $r = $s->fetchAll(PDO::FETCH_COLUMN);
        $q = $open($f);
        $q->exec('VACUUM');
        return json_encode($r);
    },
    'sqlite3 close' => function ($f, $m) use ($slow) {
        $p = new SQLite3($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $r = $p->query($slow);
        $r->fetchArray();
        $r->finalize();
        $q = new SQLite3($f);
        $a = $q->exec('VACUUM');
        $q->close();
        $p->close();
        return json_encode([$a, file_exists("$f-wal")]);
    },
    'sqlite3 null' => function ($f, $m) use ($slow) {
        $p = new SQLite3($f);
        $p->exec("PRAGMA journal_mode = $m");
        $p->exec('CREATE TABLE t(a)');
        $p->exec("INSERT INTO t VALUES (1), (2), (3)");
        $r = $p->query($slow);
        $r->fetchArray();
        $r = null;
        $q = new SQLite3($f);
        $a = $q->exec('VACUUM');
        $q = null;
        $p = null;
        return json_encode([$a, file_exists("$f-wal")]);
    },
];
foreach ($cases as $name => $case) foreach (['delete', 'wal'] as $mode) {
    $seen = [];
    for ($i = 0; $i < $n; $i++) {
        $f = "$dir/" . md5($name . $mode) . "$i.db";
        try { $r = $case($f, $mode); } catch (Throwable $e) { $r = $e->getMessage(); }
        $seen[$r] = ($seen[$r] ?? 0) + 1;
        foreach (glob("$f*") as $old) unlink($old);
    }
    echo "$name, $mode: ", json_encode($seen), "\n";
}
