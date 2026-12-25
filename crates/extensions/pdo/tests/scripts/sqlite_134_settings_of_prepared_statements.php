<?php
// SQLite sets it while it compiles, and compiles again what has expired.
foreach (['foreign_keys' => [1, 0], 'recursive_triggers' => [1, 0], 'cache_size' => [55, 66], 'synchronous' => [1, 0], 'temp_store' => [2, 1]] as $name => [$one, $two]) {
    foreach (['exec', 'prepare only', 'prepare', 'exec more', 'schema'] as $how) {
        $p = new PDO('sqlite::memory:');
        $read = function () use ($p, $name) { echo $p->query("PRAGMA $name")->fetchColumn(), ' '; };
        $change = function ($value) use ($p, $name, $how, &$n) {
            match ($how) {
                'exec' => $p->exec("PRAGMA $name = $value"),
                'prepare only' => $p->prepare("PRAGMA $name = $value"),
                'prepare' => $p->prepare("PRAGMA $name = $value")->execute(),
                'exec more' => $p->exec("PRAGMA $name = $value; SELECT 1"),
                'schema' => $p->exec("PRAGMA $name = $value") . $p->exec('CREATE TABLE t' . $n++ . '(a)'),
            };
        };
        $n = 0;
        echo $name, ' ', $how, ': ';
        $read();
        $s = $p->prepare("PRAGMA $name = $one"); $read();
        $change($two); $read();
        $s->execute(); $read();
        $change($two); $read();
        $s->execute(); $read();
        $s->execute(); $read();
        $change($two); $read();
        $t = $p->prepare("PRAGMA $name = $two"); $s->execute(); $read();
        $t->execute(); $read();
        $s->execute(); $read();
        echo "\n";
    }
}
// A setting that was prepared first and runs last, with something else in between.
foreach (['foreign_keys' => 0, 'cache_size' => 66, 'temp_store' => 1] as $name => $two) {
    foreach (['CREATE TABLE t(a)', 'PRAGMA foreign_keys = 1', 'SELECT 1; PRAGMA recursive_triggers = 1', 'PRAGMA user_version = 3', 'PRAGMA synchronous = 1', "ATTACH ':memory:' AS more"] as $between) {
        $p = new PDO('sqlite::memory:');
        $one = $p->prepare("PRAGMA $name = " . ($name == 'cache_size' ? 55 : $two + 1));
        $two_ = $p->prepare("PRAGMA $name = $two");
        $p->exec($between);
        $one->execute(); echo $p->query("PRAGMA $name")->fetchColumn(), ' ';
        $two_->execute(); echo $p->query("PRAGMA $name")->fetchColumn(), ' ';
        $one->execute(); echo $p->query("PRAGMA $name")->fetchColumn(), ' ', $name, ' ', $between, "\n";
    }
}
